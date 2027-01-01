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
//! - `Supplemental_Fact(<Root>) -> Supplemental`: the typed fact built from the
//!   supplemental manifest: the one reader for the
//!   Land.LanguageAssociationsSupplemental/1 JSON boundary. It verifies the
//!   schema tag and returns the sorted, deduplicated `Languages`, `Aliases` and
//!   `AlwaysIDs` rows; `From_Facts` shares the same validation, so the typed
//!   fact and the derivation never disagree.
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

use super::Model::{InputDigest, Supplemental_Schema};

/// Relative path of the knowledge store holding the typed contribution rows.
pub const Contribution_Path: &str = "Target/Knowledge.redb";

/// Canonical section input recorded in the certificate: the contribution
/// fact rows, not the whole store file.
pub const Contribution_Fact: &str =
	"Target/Knowledge.redb#Upstream.Contribution";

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
	if Contributions.Schema != "Land.VSCodeContributions/1" {
		return Err(format!(
			"language-association fact {Contribution_Path} has schema `{}`, expected `Land.VSCodeContributions/1`; run `Rest Fact`",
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

/// Read both canonical inputs under `Root`.
pub fn Fn(Root: &Path) -> Result<InputFacts, String> {
	let Store_Path = Root.join(Contribution_Path);

	let Fact = Store::Upstream::Contribution::Read(&Store_Path).map_err(|Why| {
		format!(
			"language-association input {} is missing or unreadable: {Why}; run `Rest Fact` to publish the contribution rows",

			Store_Path.display()
		)
	})?;

	let Contributions = ContributionFact {
		Schema: Fact.Schema,

		Scanned: Fact.Scanned as usize,

		Skipped: Fact.Skipped as usize,

		Extensions: Fact
			.Extensions
			.into_iter()
			.map(|Each| {
				ManifestExtension {
					ID: Each.ID,

					Directory: Each.Directory,

					Languages: Each
						.Languages
						.into_iter()
						.map(|Language| {
							ManifestLanguage {
								ID: Language.ID,

								Aliases: Language.Aliases.unwrap_or_default(),

								Extensions: Language
									.Extensions
									.unwrap_or_default(),

								Filenames: Language.Filenames,

								FilenamePatterns: Language.FilenamePatterns,
							}
						})
						.collect(),
				}
			})
			.collect(),
	};

	let Value =
		Store::Upstream::Contribution::Value(&Store_Path).map_err(|Why| {
			format!("language-association fact {Contribution_Path}: {Why}")
		})?;

	let Bytes = serde_json::to_vec(&Value).map_err(|Why| {
		format!("language-association fact {Contribution_Path}: {Why}")
	})?;

	let Supplemental_File = Root.join(Supplemental_Path);

	let Supplemental_Text = Hosted::Scan::File::Text(&Supplemental_File)
		.map_err(|Why| {
			format!(
				"language-association input {} is missing or unreadable: {Why}",
				Supplemental_File.display()
			)
		})?;

	From_Facts(Contributions, &Bytes, &Supplemental_Text)
}
