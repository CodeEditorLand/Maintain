//! # AssetTables::Facts: read the canonical asset-table inputs
//!
//! ## Contract
//!
//! - `Contribution_Path`: the Rest contribution fact rows in
//!   `Target/Knowledge.redb`, the one upstream source of built-in extension
//!   theme rows.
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

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use serde::Deserialize;

use super::Model::{AssetRow, GalleryRow, InputDigest};

/// Land-root-relative directory holding the Land-local icon art sources.
pub const Icon_Source_Directory: &str = "Element/Mountain";

/// Upstream codicon library declaration file.
pub const Codicon_Library_Path: &str = "Dependency/Microsoft/Dependency/Editor/src/vs/base/common/codiconsLibrary.ts";

/// Upstream codicon metadata declaration file.
pub const Codicon_Metadata_Path: &str = "Dependency/Microsoft/Dependency/Editor/src/vs/base/common/codiconsMetadata.ts";

/// Authored product document carrying the extension gallery configuration.
pub const Gallery_Product_Path: &str =
	Common::Profile::Layout::Manifest::ProductManifest::Const;

/// Gallery keys projected into typed rows.
pub const Gallery_Keys: &[&str] =
	&["serviceUrl", "itemUrl", "resourceUrlTemplate"];

/// Relative path of the knowledge store holding the typed contribution rows.
pub const Contribution_Path: &str =
	Common::Profile::Layout::Build::StoreFile::Const;

/// Canonical section input recorded in the certificate: the contribution
/// fact rows, not the whole store file.
pub const Contribution_Fact: &str =
	"Target/Knowledge.redb#Upstream.Contribution";

/// Relative path of the single authored MIME extension table.
pub const MIME_Path: &str = "Substrate/Hosted/Source/MIME/FromExtension.rs";

/// Relative path of the pinned editor's built-in extensions tree.
pub const Editor_Extensions_Path: &str =
	"Dependency/Microsoft/Dependency/Editor/extensions";

/// One built-in theme contribution row from the contribution fact.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ThemeContribution {

	pub ID: String,

	pub Kind: String,

	pub Label: String,

	pub UITheme: String,

	pub Path: String,
}

/// One built-in extension manifest's theme contribution rows.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ManifestExtension {

	pub ID: String,

	pub Directory: String,

	pub Themes: Vec<ThemeContribution>,
}

/// The `Land.VSCodeContributions/1` fact projected to its theme rows.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct ContributionFact {

	pub Schema: String,

	pub Extensions: Vec<ManifestExtension>,
}

/// Typed input facts plus the input digests recorded by the certificate.
pub struct InputFacts {

	pub Contributions: ContributionFact,

	/// Extension directory -> raw `package.nls.json` text; `None` when the
	/// extension ships no label table.
	pub NLS: BBTreeMap<String, Option<String>>,

	/// Sorted relative `package.nls.json` paths of optional label tables that
	/// are absent from the pinned editor. Absence is attested in the output
	/// and certificate metadata, never as a `Missing` digest row.
	pub Absent_Optional_Inputs: Vec<String>,

	/// Declared asset files (icon art, theme files, codicon declarations,
	/// gallery product), sorted by path.
	pub Assets: Vec<AssetRow>,

	/// Extension gallery configuration rows from the product document.
	pub Gallery: Vec<GalleryRow>,

	pub Inputs: Vec<InputDigest>,
}

/// Declare one asset file, merging consumer edges for a shared path.
fn Push_Asset(
	Assets: &mut Vec<AssetRow>,

	Root: &Path,

	Relative: &str,

	Kind: &str,

	Consumers: &[&str],
) {

	if let Some(Existing) = Assets.iter_mut().find(|Each| Each.Path == Relative)

	{
		for Consumer in Consumers {
			if !Existing.Consumers.iter().any(|Each| Each == Consumer) {
				Existing.Consumers.push((*Consumer).to_string());
			}
		}

		return;
	}

	let Streamed = Hosted::Digest::Stream::Read(&Root.join(Relative)).ok();

	let Present = Streamed.is_some();

	let (SHA256, Bytes) = match Streamed {
		Some((Digest, Bytes)) => (Digest, Bytes),

		None => (String::new(), 0),
	};

	Assets.push(AssetRow {
		Path: Relative.to_string(),

		Kind: Kind.to_string(),

		Bytes,

		SHA256,

		Present,

		Consumers: Consumers.iter().map(|Each| (*Each).to_string()).collect(),
	});
}

/// Read the authored product gallery rows.
fn Read_Gallery(Root: &Path) -> Vec<GalleryRow> {

	let Ok(Text) = Hosted::Scan::File::Text(&Root.join(Gallery_Product_Path))

	else {
		return Vec::new();
	};

	let Ok(Product) = serde_json::from_str::<serde_json::Value>(&Text) else {
		return Vec::new();
	};

	let Some(Gallery) = Product.get("extensionsGallery") else {
		return Vec::new();
	};

	Gallery_Keys
		.iter()
		.filter_map(|Key| {
			Gallery.get(*Key).and_then(|Each| Each.as_str()).map(|Value| {
				GalleryRow {
					Key: (*Key).to_string(),

					Value: Value.to_string(),

					Consumer: String::from(
						"Rest::Extension::Builtin::Gallery::Configured",
					),
				}
			})
		})
		.collect()
}

fn Digest_Of(Relative: &str, Bytes: &[u8]) -> InputDigest {

	InputDigest {
		Path: Relative.to_string(),

		Kind: String::from("File"),

		SHA256: Hosted::Digest::Bytes::Fn(Bytes),

		Bytes: Bytes.len() as u64,
	}
}

/// Stream one file's SHA-256 and byte length into an input digest row.
fn Digest_File(Relative: &str, Path: &Path) -> Result<InputDigest, String> {

	let (SHA256, Bytes) =
		Hosted::Digest::Stream::Read(Path).map_err(|Why| {
			format!("asset-table input {} is unreadable: {Why}", Path.display())
		})?;

	Ok(InputDigest {
		Path: Relative.to_string(),

		Kind: String::from("File"),

		SHA256,

		Bytes,
	})
}

fn Read_Fact(Root: &Path) -> Result<ContributionFact, String> {

	let Fact = Store::Upstream::Contribution::Read(&Root.join(Contribution_Path))
		.map_err(|Why| {
			format!(
				"asset-table fact {Contribution_Path}: {Why}; run `Rest Fact` to publish the contribution rows"
			)
		})?;

	if Fact.Schema != "Land.VSCodeContributions/1" {
		return Err(format!(
			"asset-table fact {Contribution_Path} has schema `{}`, expected `Land.VSCodeContributions/1`; run `Rest Fact`",

			Fact.Schema
		));
	}

	Ok(ContributionFact {
		Schema: Fact.Schema,

		Extensions: Fact
			.Extensions
			.into_iter()
			.map(|Each| {
				ManifestExtension {
					ID: Each.ID,

					Directory: Each.Directory,

					Themes: Each
						.Themes
						.into_iter()
						.map(|Theme| {
							ThemeContribution {
								ID: Theme.ID,

								Kind: Theme.Kind,

								Label: Theme.Label,

								UITheme: Theme.UITheme,

								Path: Theme.Path,
							}
						})
						.collect(),
				}
			})
			.collect(),
	})
}

/// Sorted relative `package.nls.json` paths for every theme-contributing
/// extension.
pub fn NLS_Paths(Root: &Path) -> Result<Vec<String>, String> {

	let Contributions = Read_Fact(Root)?;

	let mut Paths: Vec<String> = Vec::new();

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
pub fn Fn(Root: &Path) -> Result<InputFacts, String> {

	let MIME_File = Root.join(MIME_Path);

	let MIME = Digest_File(MIME_Path, &MIME_File)?;

	let Contributions = Read_Fact(Root)?;

	let Contribution_Value =
		Store::Upstream::Contribution::Value(&Root.join(Contribution_Path))
			.map_err(|Why| {
				format!("asset-table fact {Contribution_Path}: {Why}")
			})?;

	let Contribution_Bytes =
		serde_json::to_vec(&Contribution_Value).map_err(|Why| {
			format!("asset-table fact {Contribution_Path}: {Why}")
		})?;

	let mut Inputs =
		vec![MIME, Digest_Of(Contribution_Fact, &Contribution_Bytes)];

	let mut NLS: BBTreeMap<String, Option<String>> = BBTreeMap::new();

	let mut Absent_Optional_Inputs: Vec<String> = Vec::new();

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

		match Hosted::Scan::File::Text(&File) {
			Ok(Text) => {
				Inputs.push(Digest_Of(&Relative, Text.as_bytes()));

				NLS.insert(Extension.Directory.clone(), Some(Text.to_string()));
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

	let mut Assets: Vec<AssetRow> = Vec::new();

	// Icon art sources: one declared asset per distinct variant source file.
	for Variant in ::Icon::Variant::IconVariant::All {
		Push_Asset(
			&mut Assets,

			Root,

			&format!("{Icon_Source_Directory}/{}", Variant.Source_File()),

			"icon-source",

			&["Icon::Variant::Source_File", "Icon::Workbench::Render"],
		);
	}

	// Theme files: one declared asset per contributed theme or icon theme.
	for Extension in &Contributions.Extensions {
		for Theme in &Extension.Themes {
			Push_Asset(
				&mut Assets,

				Root,

				&format!(
					"{Editor_Extensions_Path}/{}/{}",

					Extension.Directory,

					Theme.Path.trim_start_matches("./")
				),

				"theme-file",

				&["Sky::Bridge::InstallIconThemes"],
			);
		}
	}

	// Codicon declaration facts and the authored gallery product document.
	Push_Asset(
		&mut Assets,

		Root,

		Codicon_Library_Path,

		"codicon-definition",

		&["Sky::Bridge::InstallUIRequests"],
	);

	Push_Asset(
		&mut Assets,

		Root,

		Codicon_Metadata_Path,

		"codicon-definition",

		&["Mountain::DebugREPL::Snapshot::Icons"],
	);

	Push_Asset(
		&mut Assets,

		Root,

		Gallery_Product_Path,

		"gallery-product",

		&[
			"Rest::Extension::Builtin::Gallery::Configured",

			"Rest::Build::Emit_Gallery_Program",

			"Sky::Generated::ProductIdentity",
		],
	);

	Assets.sort_by(|Left, Right| Left.Path.cmp(&Right.Path));

	Ok(InputFacts {
		Contributions,
		NLS,
		Absent_Optional_Inputs,
		Assets,
		Gallery: Read_Gallery(Root),
		Inputs,
	})
}

#[cfg(test)]
mod Tests {
	use super::Digest_File;

	#[test]
	fn digest_file_streams_large_input_and_reports_missing_path() {
		let Root =
			TestSupport::Scratch::Dir::Fn("land-asset-tables-facts", "digest");

		let At = Root.join("FromExtension.rs");

		let Bytes: Vec<u8> =
			(0..200_000usize).map(|Index| ((Index * 13) % 251) as u8).collect();

		std::fs::write(&At, &Bytes).expect("input write");

		let Row = Digest_File("mime", &At).expect("digest");

		assert_eq!(Row.Path, "mime");

		assert_eq!(Row.Kind, "File");

		assert_eq!(Row.SHA256, Hosted::Digest::Bytes::Fn(&Bytes));

		assert_eq!(Row.Bytes, Bytes.len() as u64);

		let Missing = Root.join("missing.rs");

		let Error = Digest_File("mime", &Missing).expect_err("missing refused");

		assert!(
			Error.contains("missing.rs") && Error.contains("unreadable"),

			"error names the missing path: {Error}"
		);

		TestSupport::Scratch::Clean::Fn(&Root);
	}
}
