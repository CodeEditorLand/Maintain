//! # LanguageAssociations::Facts: read the canonical language-association inputs
//!
//! ## Contract
//!
//! - `Contribution_Path`: the Rest contribution fact (`Target/Knowledge.redb`),
//!   the one upstream source of built-in `contributes.languages` rows.
//! - `Supplemental_Path`: the authored supplemental manifest
//!   (`Element/Mountain/Configuration/LanguageAssociations.json`) carrying
//!   marketplace-only languages Land's lexers support and legacy aliases VS
//!   Code manifests do not spell.
//! - `From_Text`: parses both documents, checks their schema tags and returns
//!   the typed rows with SHA-256 input digests; never substitutes empty tables
//!   for malformed input.
//! - `Fn(<LandRoot>)`: reads both files and delegates to `From_Text`.
//! - `Supplemental_Fact(<Text>) -> Supplemental`: the typed fact built from the
//!   supplemental manifest: the one reader for the
//!   Land.LanguageAssociationsSupplemental/1 JSON boundary. It verifies the
//!   schema tag and returns the declared-order `Languages`, `Aliases` and
//!   `AlwaysIDs` rows; `From_Facts` shares the same validation, so the typed
//!   fact and the derivation never disagree.
//! - `Supplemental_At(<Root>) -> Supplemental`: the canonical supplemental
//!   manifest reader under `Root` (same text/schema checks).
//! - `Language_IDs(<Root>, &Store::Upstream::Contribution::Fact)` /
//!   `Language_IDs_Of(&ContributionFact, &Supplemental) -> Language_ID_Set`:
//!   canonical language-id/AlwaysIDs extraction shared by this derivation and
//!   CodegenIdentity. `Contributed` is the sorted unique 75-id vocabulary set
//!   (contribution extension languages + supplemental `Languages`, excluding
//!   `AlwaysIDs`); `AlwaysIDs` is the sorted unique always-present set;
//!   `Language_ID_Set::All()` is the sorted unique 76-id association baseline.
//!   `Language_IDs` accepts an already-read Store contribution fact so
//!   CodegenIdentity reads the store once, and reads only the supplemental
//!   manifest through this owner.
//! - `Filenames` and `FilenamePatterns` are `Option<Vec<String>>` so a stale
//!   contribution fact produced before the Rest manifest projection emitted
//!   those fields is distinguishable from a language that genuinely declares
//!   none; `Compute` refuses the former with the `Rest Fact` instruction.
//!
//! ## Limits
//!
//! - Reads only the two fingerprinted files; it does not scan the vendored
//!   `extensions/*/package.json` tree (Rest owns that scan).

use std::path::Path;

use serde::Deserialize;

use bbtree::unsync::BBTreeSet;

use super::Model::{InputDigest, Language_ID_Set, Supplemental_Schema};

/// Relative path of the knowledge store holding the typed contribution rows.
pub const Contribution_Path: &str = "Target/Knowledge.redb";

/// Canonical section input recorded in the certificate: the contribution
/// fact rows, not the whole store file.
pub const Contribution_Fact: &str =
	"Target/Knowledge.redb#Upstream.Contribution";

/// The expected Rest contribution fact schema tag.
pub const Contribution_Schema: &str = "Land.VSCodeContributions/1";

/// Relative path of the authored supplemental manifest.
pub const Supplemental_Path: &str =
	"Element/Mountain/Configuration/LanguageAssociations.json";

/// One built-in language declaration from a manifest contribution row.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestLanguage {
	pub ID: String,

	pub Aliases: Vec<String>,

	pub Extensions: Vec<String>,

	/// `None` when the fact predates the field; `Some(empty)` is a real empty
	/// declaration.
	pub Filenames: Option<Vec<String>>,

	/// `None` when the fact predates the field; `Some(empty)` is a real empty
	/// declaration.
	pub FilenamePatterns: Option<Vec<String>>,
}

/// One built-in extension manifest's language contribution rows.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestExtension {
	pub ID: String,

	pub Directory: String,

	pub Languages: Vec<ManifestLanguage>,
}

/// The `Land.VSCodeContributions/1` fact projected to its language rows.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ContributionFact {
	pub Schema: String,

	pub Scanned: usize,

	pub Skipped: usize,

	pub Extensions: Vec<ManifestExtension>,
}

/// One supplemental language appended after the built-in manifests.
#[derive(Clone, Debug, Default, Deserialize, serde::Serialize)]
#[serde(default)]
pub struct SupplementalLanguage {
	pub ID: String,

	pub Aliases: Vec<String>,

	pub Extensions: Vec<String>,

	pub Filenames: Vec<String>,

	pub FilenamePatterns: Vec<String>,
}

/// One supplemental lowercased alias mapping to an existing language id.
#[derive(Clone, Debug, Default, Deserialize, serde::Serialize)]
#[serde(default)]
pub struct SupplementalAlias {
	pub Alias: String,

	pub Language: String,
}

/// The authored supplemental manifest.
#[derive(Clone, Debug, Default, Deserialize, serde::Serialize)]
#[serde(default)]
pub struct Supplemental {
	pub Schema: String,

	pub Languages: Vec<SupplementalLanguage>,

	pub Aliases: Vec<SupplementalAlias>,

	pub AlwaysIDs: Vec<String>,
}

/// Typed input facts plus the input digests recorded by the certificate.
pub struct InputFacts {
	pub Contributions: ContributionFact,

	pub Supplemental: Supplemental,

	pub Inputs: Vec<InputDigest>,
}

fn Digest_Of(Relative: &str, Bytes: &[u8]) -> InputDigest {
	InputDigest {
		Path: Relative.to_string(),

		SHA256: Hosted::Digest::Bytes::Fn(Bytes),

		Bytes: Bytes.len() as u64,
	}
}

/// The typed `Land.LanguageAssociationsSupplemental/1` fact: parse one
/// supplemental manifest text, refuse a foreign or missing schema tag, and
/// return the typed rows in the manifest's declared order. `From_Facts`
/// validates with this same parser, so the typed fact and the derivation
/// share one schema contract; the declaration order is load-bearing for the
/// last-registered alias rule in `Compute`, so it is never re-sorted here.
pub fn Supplemental_Fact(Text: &str) -> Result<Supplemental, String> {
	let Supplemental: Supplemental =
		serde_json::from_str(Text).map_err(|Why| {
			format!(
				"language-association supplemental {Supplemental_Path}: {Why}"
			)
		})?;

	if Supplemental.Schema != Supplemental_Schema {
		return Err(format!(
			"language-association supplemental {Supplemental_Path} has schema `{}`, expected `{Supplemental_Schema}`",
			Supplemental.Schema
		));
	}

	Ok(Supplemental)
}

/// Join the typed contribution rows with the supplemental manifest text and
/// compute their input digests.
pub fn From_Facts(
	Contributions: ContributionFact,

	Contribution_Bytes: &[u8],

	Supplemental_Text: &str,
) -> Result<InputFacts, String> {
	if Contributions.Schema != Contribution_Schema {
		return Err(format!(
			"language-association fact {Contribution_Path} has schema `{}`, expected `{Contribution_Schema}`; run `Rest Fact`",
			Contributions.Schema
		));
	}

	let Supplemental = Supplemental_Fact(Supplemental_Text)?;

	Ok(InputFacts {
		Contributions,
		Supplemental,
		Inputs: vec![
			Digest_Of(Contribution_Fact, Contribution_Bytes),
			Digest_Of(Supplemental_Path, Supplemental_Text.as_bytes()),
		],
	})
}

/// Project one already-read Store contribution fact into the owner language-row
/// shape.
fn Contributions_From_Store(
	Fact: &Store::Upstream::Contribution::Fact,
) -> ContributionFact {
	ContributionFact {
		Schema: Fact.Schema.clone(),

		Scanned: Fact.Scanned as usize,

		Skipped: Fact.Skipped as usize,

		Extensions: Fact
			.Extensions
			.iter()
			.map(|Each| ManifestExtension {
				ID: Each.ID.clone(),

				Directory: Each.Directory.clone(),

				Languages: Each
					.Languages
					.iter()
					.map(|Language| ManifestLanguage {
						ID: Language.ID.clone(),

						Aliases: Language.Aliases.clone().unwrap_or_default(),

						Extensions: Language
							.Extensions
							.clone()
							.unwrap_or_default(),

						Filenames: Language.Filenames.clone(),

						FilenamePatterns: Language
							.FilenamePatterns
							.clone(),
					})
					.collect(),
			})
			.collect(),
	}
}

/// Read the supplemental manifest text under `Root`.
fn Read_Supplemental_Text(Root: &Path) -> Result<String, String> {
	let Supplemental_File = Root.join(Supplemental_Path);

	Hosted::Scan::File::Text(&Supplemental_File).map_err(|Why| {
		format!(
			"language-association input {} is missing or unreadable: {Why}",
			Supplemental_File.display()
		)
	})
}

/// Read and validate the supplemental manifest under `Root` through the one
/// typed `Land.LanguageAssociationsSupplemental/1` boundary.
pub fn Supplemental_At(Root: &Path) -> Result<Supplemental, String> {
	Supplemental_Fact(&Read_Supplemental_Text(Root)?)
}

/// Canonical language-id/AlwaysIDs extraction from one already-read Store
/// contribution fact and the supplemental manifest under `Root`.
///
/// `Contributed` holds the sorted unique language ids contributed by extension
/// languages and supplemental `Languages` rows (the 75-id compile-time
/// vocabulary set; `AlwaysIDs` excluded); `AlwaysIDs` holds the sorted unique
/// supplemental always-present ids; `All` is their sorted unique union (the
/// 76-id generated association baseline).
pub fn Language_IDs(
	Root: &Path,

	Contributions: &Store::Upstream::Contribution::Fact,
) -> Result<Language_ID_Set, String> {
	if Contributions.Schema != Contribution_Schema {
		return Err(format!(
			"language-association fact {Contribution_Path} has schema `{}`, expected `{Contribution_Schema}`; run `Rest Fact`",
			Contributions.Schema
		));
	}

	let Supplemental = Supplemental_At(Root)?;

	Language_IDs_Of(&Contributions_From_Store(Contributions), &Supplemental)
}

/// Extract the canonical contributed and always-present language ids from the
/// owner typed facts.
pub fn Language_IDs_Of(
	Contributions: &ContributionFact,

	Supplemental: &Supplemental,
) -> Result<Language_ID_Set, String> {
	let mut Contributed: BBTreeSet<String> = BBTreeSet::new();

	for Extension in &Contributions.Extensions {
		for Language in &Extension.Languages {
			let ID = Language.ID.trim();

			if !ID.is_empty() {
				Contributed.insert(ID.to_string());
			}
		}
	}

	for Language in &Supplemental.Languages {
		let ID = Language.ID.trim();

		if ID.is_empty() {
			return Err(String::from(
				"language-association supplemental language has an empty ID",
			));
		}

		Contributed.insert(ID.to_string());
	}

	let mut AlwaysIDs: BBTreeSet<String> = BBTreeSet::new();

	for Always in &Supplemental.AlwaysIDs {
		let ID = Always.trim();

		if !ID.is_empty() {
			AlwaysIDs.insert(ID.to_string());
		}
	}

	Ok(Language_ID_Set {
		Contributed: Contributed.into_iter().collect(),
		AlwaysIDs: AlwaysIDs.into_iter().collect(),
	})
}

/// Read both canonical inputs under `Root`.
pub fn Fn(Root: &Path) -> Result<InputFacts, String> {
	let Store_Path = Root.join(Contribution_Path);

	let Fact = Store::Upstream::Contribution::Read(&Store_Path).map_err(|Why| {
		format!(
			"language-association input {} is missing or unreadable: {Why}; run `Rest Fact` to publish the contribution rows",

			Store_Path.display()
		)
	})?;

	let Contributions = Contributions_From_Store(&Fact);

	let Value =
		Store::Upstream::Contribution::Value(&Store_Path).map_err(|Why| {
			format!("language-association fact {Contribution_Path}: {Why}")
		})?;

	let Bytes = serde_json::to_vec(&Value).map_err(|Why| {
		format!("language-association fact {Contribution_Path}: {Why}")
	})?;

	let Supplemental_Text = Read_Supplemental_Text(Root)?;

	From_Facts(Contributions, &Bytes, &Supplemental_Text)
}
