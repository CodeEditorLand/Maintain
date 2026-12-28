//! # AssetTables::Facts: read the canonical asset-table inputs
//!
//! ## Contract
//!
//! - `Contribution_Path`: the Rest contribution fact
//!   (`Element/Rest/Generated/Fact/contributions.json`), the one upstream
//!   source of built-in extension theme rows.
//! - `MIME_Path`: the authored `Hosted::MIME::FromExtension` source file,
//!   digested as the provenance input of the MIME projection.
//! - `Editor_Extensions_Path`: the pinned editor tree whose
//!   `<Directory>/package.nls.json` label tables resolve `%key%` theme labels.
//! - `Fn(<LandRoot>)`: parses the fact, checks its schema tag and returns the
//!   typed rows with SHA-256 input digests; a missing optional label table is
//!   recorded by path in `Absent_Optional_Inputs`, never as a `Missing` digest
//!   row, error or empty label.
//! - `NLS_Paths`: the sorted relative label-table paths for every
//!   theme-contributing extension, shared by `Fn` and the domain fingerprint.
//!
//! ## Limits
//!
//! - Reads only the fact, the MIME source and the label tables; it never scans
//!   `extensions/*/package.json` (Rest owns that scan).

use std::{collections::BTreeMap, path::Path};

use serde::Deserialize;

use super::Model::InputDigest;

/// Relative path of the canonical Rest contribution fact.
pub const Contribution_Path:&str =
	"Element/Rest/Generated/Fact/contributions.json";

/// Relative path of the single authored MIME extension table.
pub const MIME_Path:&str = "Substrate/Hosted/Source/MIME/FromExtension.rs";

/// Relative path of the pinned editor's built-in extensions tree.
pub const Editor_Extensions_Path:&str =
	"Dependency/Microsoft/Dependency/Editor/extensions";

/// One built-in theme contribution row from the contribution fact.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ThemeContribution {
	pub ID:String,

	pub Kind:String,

	pub Label:String,

	pub UITheme:String,

	pub Path:String,
}

/// One built-in extension manifest's theme contribution rows.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestExtension {
	pub ID:String,

	pub Directory:String,

	pub Themes:Vec<ThemeContribution>,
}

/// The `Land.VSCodeContributions/1` fact projected to its theme rows.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ContributionFact {
	pub Schema:String,

	pub Extensions:Vec<ManifestExtension>,
}

/// Typed input facts plus the input digests recorded by the certificate.
pub struct InputFacts {
	pub Contributions:ContributionFact,

	/// Extension directory -> raw `package.nls.json` text; `None` when the
	/// extension ships no label table.
	pub NLS:BTreeMap<String, Option<String>>,

	/// Sorted relative `package.nls.json` paths of optional label tables that
	/// are absent from the pinned editor. Absence is attested in the output
	/// and certificate metadata, never as a `Missing` digest row.
	pub Absent_Optional_Inputs:Vec<String>,

	pub Inputs:Vec<InputDigest>,
}

fn Digest_Of(Relative:&str, Bytes:&[u8]) -> InputDigest {
	InputDigest {
		Path:Relative.to_string(),

		Kind:String::from("File"),

		SHA256:Hosted::Digest::Bytes::Fn(Bytes),

		Bytes:Bytes.len() as u64,
	}
}

fn Parse_Fact(Text:&str) -> Result<ContributionFact, String> {
	let Contributions:ContributionFact =
		serde_json::from_str(Text).map_err(|Why| {
			format!("asset-table fact {Contribution_Path}: {Why}")
		})?;

	if Contributions.Schema != "Land.VSCodeContributions/1" {
		return Err(format!(
			"asset-table fact {Contribution_Path} has schema `{}`, expected `Land.VSCodeContributions/1`; run `Rest Fact`",
			Contributions.Schema
		));
	}

	Ok(Contributions)
}

/// Sorted relative `package.nls.json` paths for every theme-contributing
/// extension.
pub fn NLS_Paths(Root:&Path) -> Result<Vec<String>, String> {
	let Contribution_File = Root.join(Contribution_Path);

	let Contribution_Text = std::fs::read_to_string(&Contribution_File)
		.map_err(|Why| {
			format!(
				"asset-table input {} is missing or unreadable: {Why}; run `Rest Fact` to regenerate the contribution fact",

				Contribution_File.display()
			)
		})?;

	let Contributions = Parse_Fact(&Contribution_Text)?;

	let mut Paths:Vec<String> = Vec::new();

	for Extension in &Contributions.Extensions {
		if Extension.Themes.is_empty() {
			continue;
		}

		let Relative = format!(
			"{Editor_Extensions_Path}/{}/package.nls.json",
			Extension.Directory
		);

		if !Paths.contains(&Relative) {
			Paths.push(Relative);
		}
	}

	Paths.sort();

	Ok(Paths)
}

/// Read every canonical input under `Root`.
pub fn Fn(Root:&Path) -> Result<InputFacts, String> {
	let MIME_File = Root.join(MIME_Path);

	let MIME_Bytes = std::fs::read(&MIME_File).map_err(|Why| {
		format!(
			"asset-table input {} is unreadable: {Why}",
			MIME_File.display()
		)
	})?;

	let Contribution_File = Root.join(Contribution_Path);

	let Contribution_Text = std::fs::read_to_string(&Contribution_File)
		.map_err(|Why| {
			format!(
				"asset-table input {} is missing or unreadable: {Why}; run `Rest Fact` to regenerate the contribution fact",

				Contribution_File.display()
			)
		})?;

	let Contributions = Parse_Fact(&Contribution_Text)?;

	let mut Inputs = vec![
		Digest_Of(MIME_Path, &MIME_Bytes),
		Digest_Of(Contribution_Path, Contribution_Text.as_bytes()),
	];

	let mut NLS:BTreeMap<String, Option<String>> = BTreeMap::new();

	let mut Absent_Optional_Inputs:Vec<String> = Vec::new();

	for Extension in &Contributions.Extensions {
		if Extension.Themes.is_empty() || NLS.contains_key(&Extension.Directory)
		{
			continue;
		}

		let Relative = format!(
			"{Editor_Extensions_Path}/{}/package.nls.json",
			Extension.Directory
		);

		let File = Root.join(&Relative);

		match std::fs::read_to_string(&File) {
			Ok(Text) => {
				Inputs.push(Digest_Of(&Relative, Text.as_bytes()));

				NLS.insert(Extension.Directory.clone(), Some(Text));
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {
				// The label table is optional: an extension may ship literal
				// labels without any package.nls.json. The fingerprint still
				// hashes the `<missing>` marker, and the absence is attested
				// in output/certificate metadata instead of a Missing digest
				// row that every freshness verifier must treat as a missing
				// required input.
				if !Absent_Optional_Inputs.contains(&Relative) {
					Absent_Optional_Inputs.push(Relative);
				}

				NLS.insert(Extension.Directory.clone(), None);
			},

			Err(Why) => {
				return Err(format!(
					"asset-table input {} is unreadable: {Why}",
					File.display()
				));
			},
		}
	}

	Absent_Optional_Inputs.sort();

	Ok(InputFacts { Contributions, NLS, Absent_Optional_Inputs, Inputs })
}
