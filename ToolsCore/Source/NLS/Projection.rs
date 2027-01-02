//! # ToolsCore::NLS::Projection: typed NLS bundles and locale registry
//!
//! ## Contract
//!
//! - `Derive(Root) -> Result<Output, String>`: reads the pinned upstream
//!   extension manifests' `package.nls*.json` bundles and the upstream
//!   `build/lib/i18n.ts` locale registry, folds them with the authored
//!   `Common::Localization::LocaleLabels::LOCALE_LABELS` registry and renders
//!   four deterministic typed projections:
//!   - `Element/Common/Configuration/Source/Generated/NLS/PackageBundles.rs`
//!   - `Element/Common/Configuration/Source/Generated/NLS/Locales.rs`
//!   - `Element/Sky/Source/Generated/NLS/PackageBundles.ts`
//!   - `Element/Sky/Source/Generated/NLS/Locales.ts`
//!   Every package-bundle projection also emits the sorted distinct message
//!   keys as typed lookups: `MESSAGE_KEYS`, `Message_Key` and
//!   `Find_Message_Key` in Rust; `PACKAGE_NLS_KEYS`, `PackageNLSKey` and
//!   `FindPackageNLSKey` in TypeScript. `Common::Localization::Resolver` owns
//!   the runtime bundle plan, default-row assembly, placeholder resolution and
//!   locale labels over these generated tables.
//! - `Digest_Of`: SHA-256 over the canonical typed rows, embedded in every
//!   generated file together with the canonical provenance banner, source note
//!   and regeneration command.
//! - `Drift(Root) -> Result<Vec<String>, String>`: compares each rendered
//!   projection with the committed file and reports missing or stale paths
//!   without writing.
//! - `Input_Files(Root)`: the exact relative upstream inputs fingerprinted by
//!   `Tools::Derive::NLSDomain` (the locale registry and every pinned
//!   `package.nls*.json` file).
//! - `MUST` produce the same rows and bytes for the same inputs: directories,
//!   files, rows and labels are ordered explicitly and no clock, environment or
//!   absolute root enters the output or digest.
//! - Refuses an unreadable or malformed upstream input with a labelled error
//!   instead of emitting a partial table.
//!
//! ## Limits
//!
//! - Reads only the pinned upstream tree; locale overlays for extensions that
//!   are installed later remain the runtime `Common::Localization::Resolver`
//!   concern (it reads `package.nls.<locale>.json` only for the requested
//!   locales).
//! - The upstream `build/lib/i18n.ts` arrays supply ids, folder names and
//!   translation ids only; display labels come from the authored
//!   `Common::Localization::LocaleLabels` registry.
//! - No JSON intermediate is written: rows are typed structs rendered directly
//!   to Rust and TypeScript.
//! - `Locale_Visitor` is the internal lifetime-bound OXC AST visitor that
//!   accumulates `LocaleRow`s and discovery flags; it is parser mechanism
//!   state, not a domain row or Container body.
//!
//! Because: extension manifest localization and locale labels are derived once
//! from the pinned inputs into typed projections that consumers compile, while
//! `Maintain Build` regenerates and `Validate --Only nls` checks them.

/// Validates one PackageRow row: Key is required.
pub fn Validate_PackageRow(Body: &PackageRow) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("ToolsCorePackageRow: Key is required"));
	}

	Ok(())
}

// Canonical ToolsCorePackageRow Container kind (`Body = PackageRow`).
Carrier::Define_Container_Kind!(
	PackageRowKind,
	"ToolsCorePackageRow",
	PackageRow,
	Columns = ["Extension", "Locale", "Key", "Message", "Comment"],
	Validate = Validate_PackageRow
);

/// Canonical Container row for one PackageRow.
pub type PackageRowContainer = Carrier::Row<PackageRowKind>;

impl PackageRow {
	/// Wraps this PackageRow row as one canonical Container row.
	pub fn As_Container(&self) -> PackageRowContainer {
		PackageRowContainer::From_Body(
			format!("ToolsCorePackageRow:{}", self.Key),
			self.clone(),
		)
	}
}

/// Validates one LocaleRow row: ID is required.
pub fn Validate_LocaleRow(Body: &LocaleRow) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("ToolsCoreLocaleRow: ID is required"));
	}

	Ok(())
}

// Canonical ToolsCoreLocaleRow Container kind (`Body = LocaleRow`).
Carrier::Define_Container_Kind!(
	LocaleRowKind,
	"ToolsCoreLocaleRow",
	LocaleRow,
	Columns = ["ID", "Folder", "Translation", "Default"],
	Validate = Validate_LocaleRow
);

/// Canonical Container row for one LocaleRow.
pub type LocaleRowContainer = Carrier::Row<LocaleRowKind>;

impl LocaleRow {
	/// Wraps this LocaleRow row as one canonical Container row.
	pub fn As_Container(&self) -> LocaleRowContainer {
		LocaleRowContainer::From_Body(
			format!("ToolsCoreLocaleRow:{}", self.ID),
			self.clone(),
		)
	}
}

/// Validates one LabelRow row: Label is required.
pub fn Validate_LabelRow(Body: &LabelRow) -> Result<(), String> {
	if Body.Label.trim().is_empty() {
		return Err(String::from("ToolsCoreLabelRow: Label is required"));
	}

	Ok(())
}

// Canonical ToolsCoreLabelRow Container kind (`Body = LabelRow`).
Carrier::Define_Container_Kind!(
	LabelRowKind,
	"ToolsCoreLabelRow",
	LabelRow,
	Columns = ["Alias", "Label"],
	Validate = Validate_LabelRow
);

/// Canonical Container row for one LabelRow.
pub type LabelRowContainer = Carrier::Row<LabelRowKind>;

impl LabelRow {
	/// Wraps this LabelRow row as one canonical Container row.
	pub fn As_Container(&self) -> LabelRowContainer {
		LabelRowContainer::From_Body(
			format!("ToolsCoreLabelRow:{}", self.Label),
			self.clone(),
		)
	}
}

/// Validates one OutputFile row: Path is required.
pub fn Validate_OutputFile(Body: &OutputFile) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("ToolsCoreOutputFile: Path is required"));
	}

	Ok(())
}

// Canonical ToolsCoreOutputFile Container kind (`Body = OutputFile`).
Carrier::Define_Container_Kind!(
	OutputFileKind,
	"ToolsCoreOutputFile",
	OutputFile,
	Columns = ["Path", "Text"],
	Validate = Validate_OutputFile
);

/// Canonical Container row for one OutputFile.
pub type OutputFileContainer = Carrier::Row<OutputFileKind>;

impl OutputFile {
	/// Wraps this OutputFile row as one canonical Container row.
	pub fn As_Container(&self) -> OutputFileContainer {
		OutputFileContainer::From_Body(
			format!("ToolsCoreOutputFile:{}", self.Path),
			self.clone(),
		)
	}
}

/// Validates one Output row: Digest is required.
pub fn Validate_Output(Body: &Output) -> Result<(), String> {
	if Body.Digest.trim().is_empty() {
		return Err(String::from("ToolsCoreOutput: Digest is required"));
	}

	Ok(())
}

// Canonical ToolsCoreOutput Container kind (`Body = Output`).
Carrier::Define_Container_Kind!(
	OutputKind,
	"ToolsCoreOutput",
	Output,
	Columns = ["Packages", "Locales", "Labels", "Digest", "Files"],
	Validate = Validate_Output
);

/// Canonical Container row for one Output.
pub type OutputContainer = Carrier::Row<OutputKind>;

impl Output {
	/// Wraps this Output row as one canonical Container row.
	pub fn As_Container(&self) -> OutputContainer {
		OutputContainer::From_Body(
			format!("ToolsCoreOutput:{}", self.Digest),
			self.clone(),
		)
	}
}

use std::path::{Path, PathBuf};

/// Generator identity recorded in the provenance banner.
pub const GENERATOR_ID: &str = "Maintain Tools NLS";

/// Generator version recorded in the provenance banner.
pub const GENERATOR_VERSION: &str = "1";

/// Derivation domain id recorded in the provenance banner.
pub const DOMAIN_ID: &str = "tools.nls";

/// Exact regeneration command recorded in every generated file.
pub const REGEN: &str =
	"cargo run -q -p Maintain -- Derivations Emit --Only tools.nls";

/// Schema tag of the generated extension manifest NLS bundle table.
pub const PACKAGE_SCHEMA: &str = "Land.NLS.PackageBundles/1";

/// Schema tag of the generated locale registry.
pub const LOCALE_SCHEMA: &str = "Land.NLS.Locales/1";

/// Pinned upstream extension root relative to the Land root.
pub const UPSTREAM_EXTENSIONS: &str =
	"Dependency/Microsoft/Dependency/Editor/extensions";

/// Pinned upstream NLS build locale registry relative to the Land root.
pub const UPSTREAM_I18N: &str =
	"Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts";

/// Generated Rust extension manifest NLS bundle projection.
pub const RUST_PACKAGE_BUNDLES: &str =
	"Element/Common/Configuration/Source/Generated/NLS/PackageBundles.rs";

/// Generated Rust locale registry projection.
pub const RUST_LOCALES: &str =
	"Element/Common/Configuration/Source/Generated/NLS/Locales.rs";

/// Generated TypeScript extension manifest NLS bundle projection.
pub const TS_PACKAGE_BUNDLES: &str =
	"Element/Sky/Source/Generated/NLS/PackageBundles.ts";

/// Generated TypeScript locale registry projection.
pub const TS_LOCALES: &str = "Element/Sky/Source/Generated/NLS/Locales.ts";

/// One upstream extension manifest NLS message row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PackageRow {
	/// Extension directory name under the pinned upstream extensions root.
	pub Extension: String,

	/// Bundle locale: `default` for `package.nls.json`, otherwise the locale
	/// suffix of `package.nls.<locale>.json`.
	pub Locale: String,

	/// Message key as written in the bundle.
	pub Key: String,

	/// Default (English) message text.
	pub Message: String,

	/// Translator comment joined by newlines, or empty when absent.
	pub Comment: String,
}

/// One upstream build locale row from `build/lib/i18n.ts`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LocaleRow {
	/// Language-pack id (for example `zh-tw`).
	pub ID: String,

	/// Language-specific folder name; the id when upstream omits it.
	pub Folder: String,

	/// Translation-tool id; the id when upstream omits it.
	pub Translation: String,

	/// Whether the row comes from `defaultLanguages` rather than
	/// `extraLanguages`.
	pub Default: bool,
}

/// One authored locale display-label row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LabelRow {
	/// Accepted locale identifier alias (lowercase).
	pub Alias: String,

	/// Human-readable display label.
	pub Label: String,
}

/// One rendered generated file.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OutputFile {
	/// Repo-relative output path.
	pub Path: String,

	/// Complete file text, trailing newline included.
	pub Text: String,
}

/// Typed rows, digest and rendered files of one projection derivation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Extension manifest NLS rows sorted by extension, locale and key.
	pub Packages: Vec<PackageRow>,

	/// Upstream build locale rows in source order.
	pub Locales: Vec<LocaleRow>,

	/// Authored display-label rows sorted by alias.
	pub Labels: Vec<LabelRow>,

	/// SHA-256 of the canonical typed rows.
	pub Digest: String,

	/// The four rendered generated files.
	pub Files: Vec<OutputFile>,
}

/// Derive the typed NLS projections from the pinned upstream inputs.
///
/// # Errors
///
/// Returns a labelled error when an upstream input cannot be read, parsed or
/// does not have the expected shape.
pub fn Derive(Root: &Path) -> Result<Output, String> {
	let Packages = Collect_Package_Rows(Root)?;

	let Locales = Collect_Locale_Rows(Root)?;

	let Labels = Collect_Label_Rows();

	let Digest = Digest_Of(&Packages, &Locales, &Labels);

	let mut Derived =
		Output { Packages, Locales, Labels, Digest, Files: Vec::new() };

	Derived.Files = vec![
		OutputFile {
			Path: String::from(RUST_PACKAGE_BUNDLES),

			Text: Render_Rust_Package_Bundles(&Derived),
		},
		OutputFile {
			Path: String::from(RUST_LOCALES),

			Text: Render_Rust_Locales(&Derived),
		},
		OutputFile {
			Path: String::from(TS_PACKAGE_BUNDLES),

			Text: Render_TypeScript_Package_Bundles(&Derived),
		},
		OutputFile {
			Path: String::from(TS_LOCALES),

			Text: Render_TypeScript_Locales(&Derived),
		},
	];

	Ok(Derived)
}

/// Compare every rendered projection with the committed file.
///
/// # Errors
///
/// Returns the derivation error when the upstream inputs cannot be read.
pub fn Drift(Root: &Path) -> Result<Vec<String>, String> {
	let Derived = Derive(Root)?;

	let mut Drift = Vec::new();

	for File in &Derived.Files {
		match Hosted::Scan::File::Text(&Root.join(&File.Path)) {
			Ok(Committed) => {
				if &*Committed != File.Text.as_str() {
					Drift.push(format!("stale: {}", File.Path));
				}
			},

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
				Drift.push(format!("missing: {}", File.Path));
			},

			Err(Cause) => {
				Drift.push(format!("unreadable: {}: {Cause}", File.Path));
			},
		}
	}

	Ok(Drift)
}

/// Relative upstream input paths in deterministic order.
///
/// # Errors
///
/// Returns a labelled error when the upstream extensions root cannot be read.
pub fn Input_Files(Root: &Path) -> Result<Vec<String>, String> {
	let Base = Root.join(UPSTREAM_EXTENSIONS);

	let mut Files = vec![String::from(UPSTREAM_I18N)];

	for Directory in Read_Sorted_Directories(&Base)? {
		let Some(Extension) =
			Directory.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		for File in Read_Sorted_Files(&Directory)? {
			let Some(Name) = File.file_name().and_then(|Each| Each.to_str())
			else {
				continue;
			};

			if Locale_Of_File(Name).is_some() {
				Files.push(format!("{UPSTREAM_EXTENSIONS}/{Extension}/{Name}"));
			}
		}
	}

	Ok(Files)
}

/// SHA-256 over the canonical typed rows in deterministic order.
pub fn Digest_Of(
	Packages: &[PackageRow],

	Locales: &[LocaleRow],

	Labels: &[LabelRow],
) -> String {
	let mut Canonical = String::new();

	for Row in Packages {
		Canonical.push_str(&Row.Extension);

		Canonical.push('\0');

		Canonical.push_str(&Row.Locale);

		Canonical.push('\0');

		Canonical.push_str(&Row.Key);

		Canonical.push('\0');

		Canonical.push_str(&Row.Message);

		Canonical.push('\0');

		Canonical.push_str(&Row.Comment);

		Canonical.push('\n');
	}

	for Row in Locales {
		Canonical.push_str(&Row.ID);

		Canonical.push('\0');

		Canonical.push_str(&Row.Folder);

		Canonical.push('\0');

		Canonical.push_str(&Row.Translation);

		Canonical.push('\0');

		Canonical.push_str(match Row.Default {
			true => "1",

			false => "0",
		});

		Canonical.push('\n');
	}

	for Row in Labels {
		Canonical.push_str(&Row.Alias);

		Canonical.push('\0');

		Canonical.push_str(&Row.Label);

		Canonical.push('\n');
	}

	Hosted::Digest::Bytes::Fn(Canonical.as_bytes())
}

/// Read every pinned `package.nls*.json` bundle into typed rows.
fn Collect_Package_Rows(Root: &Path) -> Result<Vec<PackageRow>, String> {
	let Base = Root.join(UPSTREAM_EXTENSIONS);

	let mut Rows = Vec::new();

	for Directory in Read_Sorted_Directories(&Base)? {
		let Some(Extension) =
			Directory.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		for File in Read_Sorted_Files(&Directory)? {
			let Some(Name) = File.file_name().and_then(|Each| Each.to_str())
			else {
				continue;
			};

			let Some(Locale) = Locale_Of_File(Name) else {
				continue;
			};

			let Text = Hosted::Scan::File::Text(&File)
				.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

			let Value: serde_json::Value = serde_json::from_str(&Text)
				.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

			let Some(Object) = Value.as_object() else {
				return Err(format!(
					"{}: expected a JSON object of NLS entries",
					File.display()
				));
			};

			for (Key, Entry) in Object {
				let (Message, Comment) = match Entry {
					serde_json::Value::String(Message) => {
						(Message.clone(), String::new())
					},

					serde_json::Value::Object(Fields) => {
						let Some(Message) = Fields
							.get("message")
							.and_then(|Each| Each.as_str())
						else {
							continue;
						};

						let Comment = match Fields.get("comment") {
							Some(serde_json::Value::String(Comment)) => {
								Comment.clone()
							},

							Some(serde_json::Value::Array(Items)) => {
								Items
									.iter()
									.filter_map(|Each| Each.as_str())
									.collect::<Vec<_>>()
									.join("\n")
							},

							_ => String::new(),
						};

						(Message.to_string(), Comment)
					},

					_ => continue,
				};

				Rows.push(PackageRow {
					Extension: Extension.to_string(),

					Locale: Locale.to_string(),

					Key: Key.clone(),

					Message,

					Comment,
				});
			}
		}
	}

	Rows.sort_by(|Left, Right| {
		Left.Extension
			.cmp(&Right.Extension)
			.then_with(|| {
				(Left.Locale != "default").cmp(&(Right.Locale != "default"))
			})
			.then_with(|| Left.Locale.cmp(&Right.Locale))
			.then_with(|| Left.Key.cmp(&Right.Key))
	});

	Ok(Rows)
}

/// Read the upstream `defaultLanguages` and `extraLanguages` arrays.
fn Collect_Locale_Rows(Root: &Path) -> Result<Vec<LocaleRow>, String> {
	let At = Root.join(UPSTREAM_I18N);

	let Source = Hosted::Scan::File::Text(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Returned =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, &Source, "i18n.ts");

	let Diagnostics = Syntactic::TypeScript::Parse::Report::Fn(&Returned);

	if !Diagnostics.is_empty() {
		return Err(Diagnostics
			.iter()
			.map(|Each| {
				format!(
					"{}:{}: {}",
					Each.Body.Start, Each.Body.End, Each.Body.Message
				)
			})
			.collect::<Vec<_>>()
			.join("; "));
	}

	let mut Visitor = Locale_Visitor {
		Rows: Vec::new(),

		Found_Default: false,

		Found_Extra: false,
	};

	Syntactic::TypeScript::Traverse::Fn(&Returned.program, &mut Visitor);

	if !Visitor.Found_Default || !Visitor.Found_Extra {
		return Err(format!(
			"{}: expected `defaultLanguages` and `extraLanguages` arrays",
			At.display()
		));
	}

	Ok(Visitor.Rows)
}

/// Fold the authored display-label registry into sorted typed rows.
fn Collect_Label_Rows() -> Vec<LabelRow> {
	let mut Rows: Vec<LabelRow> = LOCALE_LABELS
		.iter()
		.map(|(Alias, Label)| {
			LabelRow {
				Alias: (*Alias).to_string(),
				Label: (*Label).to_string(),
			}
		})
		.collect();

	Rows.sort_by(|Left, Right| Left.Alias.cmp(&Right.Alias));

	Rows
}

/// Internal OXC AST visitor state extracting the two upstream locale arrays
/// into typed rows; carries discovery flags. Not a domain row or Container
/// body.
struct Locale_Visitor {
	Rows: Vec<LocaleRow>,

	Found_Default: bool,

	Found_Extra: bool,
}

impl<'a> Visit<'a> for Locale_Visitor {
	fn visit_variable_declarator(&mut self, It: &VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(Identifier) = &It.id else {
			return;
		};

		let Is_Default = match Identifier.name.as_str() {
			"defaultLanguages" => true,

			"extraLanguages" => false,

			_ => return,
		};

		let Some(Expression::ArrayExpression(Array)) = &It.init else {
			return;
		};

		if Is_Default {
			self.Found_Default = true;
		} else {
			self.Found_Extra = true;
		}

		for Element in &Array.elements {
			let ArrayExpressionElement::ObjectExpression(Object) = Element
			else {
				continue;
			};

			let mut ID: Option<String> = None;

			let mut Folder: Option<String> = None;

			let mut Translation: Option<String> = None;

			for Property in &Object.properties {
				let ObjectPropertyKind::ObjectProperty(Property) = Property
				else {
					continue;
				};

				let Key = match &Property.key {
					PropertyKey::StaticIdentifier(Key) => Key.name.as_str(),

					PropertyKey::StaticStringLiteral(Key) => {
						Key.value.as_str().unwrap_or("")
					},

					_ => continue,
				};

				let Value = match &Property.value {
					Expression::StringLiteral(Value) => {
						Value.value.as_str().map(str::to_string)
					},

					_ => None,
				};

				match Key {
					"id" => ID = Value,

					"folderName" => Folder = Value,

					"translationId" => Translation = Value,

					_ => {},
				}
			}

			if let Some(ID) = ID {
				let Folder = Folder.unwrap_or_else(|| ID.clone());

				let Translation = Translation.unwrap_or_else(|| ID.clone());

				self.Rows.push(LocaleRow {
					ID,
					Folder,
					Translation,
					Default: Is_Default,
				});
			}
		}
	}
}

/// The bundle locale of one upstream `package.nls*.json` filename.
fn Locale_Of_File(Name: &str) -> Option<&str> {
	if Name == "package.nls.json" {
		return Some("default");
	}

	let Locale = Name.strip_prefix("package.nls.")?.strip_suffix(".json")?;

	if Locale.is_empty() {
		return None;
	}

	Some(Locale)
}

/// Read a directory's entries sorted by filename.
///
/// Kept distinct from `Hosted::Walk::Entries`: NLS derivation must report a
/// missing or unreadable directory as an error instead of silently returning
/// an empty listing.
fn Read_Sorted_Entries(Directory: &Path) -> Result<Vec<PathBuf>, String> {
	let Entries = std::fs::read_dir(Directory)
		.map_err(|Cause| format!("{}: {Cause}", Directory.display()))?;

	let mut Paths = Entries
		.filter_map(|Each| Each.ok().map(|Each| Each.path()))
		.collect::<Vec<_>>();

	Paths.sort_by(|Left, Right| Left.file_name().cmp(&Right.file_name()));

	Ok(Paths)
}

/// Read the sorted subdirectories of one root.
fn Read_Sorted_Directories(Directory: &Path) -> Result<Vec<PathBuf>, String> {
	Ok(Read_Sorted_Entries(Directory)?
		.into_iter()
		.filter(|Each| Each.is_dir())
		.collect())
}

/// Read the sorted files of one directory.
fn Read_Sorted_Files(Directory: &Path) -> Result<Vec<PathBuf>, String> {
	Ok(Read_Sorted_Entries(Directory)?
		.into_iter()
		.filter(|Each| Each.is_file())
		.collect())
}

/// Canonical provenance generator for the NLS projections.
fn Generator() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(
		GENERATOR_ID,
		GENERATOR_VERSION,
		DOMAIN_ID,
		REGEN,
	)
	.With_Policy("CheckedIn")
}

/// Canonical banner, digest, source note and schema line.
fn Preamble(Digest: &str, Source: &str, Schema: &str) -> String {
	Generator().Code_Preamble(
		Some(Digest),
		&[format!("Source: {Source}"), format!("Schema: {Schema}")],
	)
}

/// Rust string literal for one text value.
fn Rust_String(Text: &str) -> String { format!("{:?}", Text) }

/// TypeScript string literal for one text value.
fn TypeScript_String(Text: &str) -> String {
	serde_json::to_string(Text).unwrap_or_else(|_| String::from("\"\""))
}

/// Distinct extensions and bundles in sorted rows.
fn Bundle_Counts(Packages: &[PackageRow]) -> (usize, usize) {
	let mut Mut = BBTreeSet::new();

	let Extensions: BBTreeSet<&str> =
		Packages.iter().map(|Each| Each.Extension.as_str()).collect();

	for Row in Packages {
		Mut.insert((Row.Extension.as_str(), Row.Locale.as_str()));
	}

	(Extensions.len(), Mut.len())
}

/// Distinct message keys across the pinned bundles, sorted.
fn Distinct_Message_Keys(Packages: &[PackageRow]) -> Vec<&str> {
	{
		let Eliminated: BBTreeSet<&str> =
			Packages.iter().map(|Each| Each.Key.as_str()).collect();

		Eliminated
	}
	.into_iter()
	.collect()
}

/// Render the Rust extension manifest NLS bundle projection.
pub fn Render_Rust_Package_Bundles(Derived: &Output) -> String {
	let (Extensions, Bundles) = Bundle_Counts(&Derived.Packages);

	let Message_Keys = Distinct_Message_Keys(&Derived.Packages);

	let mut Out = String::from(
		"//! # Common::Generated::NLS::PackageBundles: generated extension manifest NLS bundle table\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `SCHEMA`, `DIGEST`, `EXTENSION_COUNT`, `BUNDLE_COUNT`, `KEY_COUNT` and\n\
//!   `MESSAGE_KEY_COUNT`: schema tag, canonical row digest and row counts.\n\
//! - `Row`/`ROWS`: every pinned upstream extension manifest NLS message, sorted\n\
//!   by extension, locale and key; `Find_Default_Message` and\n\
//!   `Find_Package_Message` look one message up by extension, locale and typed\n\
//!   key.\n\
//! - `Message_Key`/`MESSAGE_KEYS`/`Find_Message_Key`: the sorted distinct message\n\
//!   keys across the pinned bundles.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Data only; `Common::Localization::Resolver` owns runtime bundle selection,\n\
//!   placeholder resolution and locale fallback over these rows.\n\
//! - Generated; edit the pinned upstream bundles and regenerate with\n\
//!   `cargo run -q -p Maintain -- Derivations Emit --Only tools.nls`.\n",
	);

	Out.push_str(&Preamble(
		&Derived.Digest,
		"Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls*.json",
		PACKAGE_SCHEMA,
	));

	Out.push_str(
		"/// Schema tag of the generated extension manifest NLS bundle table.\n",
	);

	let _ = write!(
		Out,
		"pub const SCHEMA:&str = {};\n\n",
		Rust_String(PACKAGE_SCHEMA)
	);

	Out.push_str("/// SHA-256 of the canonical typed rows.\n");

	let _ = write!(
		Out,
		"pub const DIGEST:&str = {};\n\n",
		Rust_String(&Derived.Digest)
	);

	Out.push_str(
		"/// Number of extensions with a pinned manifest NLS bundle.\n",
	);

	let _ = write!(Out, "pub const EXTENSION_COUNT:usize = {Extensions};\n\n");

	Out.push_str(
		"/// Number of pinned extension bundles (extension x locale).\n",
	);

	let _ = write!(Out, "pub const BUNDLE_COUNT:usize = {Bundles};\n\n");

	Out.push_str("/// Number of pinned extension manifest NLS messages.\n");

	let _ = write!(
		Out,
		"pub const KEY_COUNT:usize = {};\n\n",
		Derived.Packages.len()
	);

	Out.push_str(
		"/// Number of distinct message keys across the pinned extension bundles.\n",
	);

	let _ = write!(
		Out,
		"pub const MESSAGE_KEY_COUNT:usize = {};\n\n",
		Message_Keys.len()
	);

	Out.push_str(
		"/// One upstream extension manifest NLS message.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Row {\n\tpub Extension:&'static str,\n\tpub Locale:&'static str,\n\tpub Key:&'static str,\n\tpub Message:&'static str,\n\tpub Comment:&'static str,\n}\n\n",
	);

	let mut Strings: Vec<String> = vec![String::new()];

	let mut Seen: BBTreeMap<String, u16> = BBTreeMap::new();

	Seen.insert(String::new(), 0);

	let mut Extension: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Locale: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Key: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Message: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Comment: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	for Row in &Derived.Packages {
		Extension.push(Intern(&Row.Extension, &mut Strings, &mut Seen));

		Locale.push(Intern(&Row.Locale, &mut Strings, &mut Seen));

		Key.push(Intern(&Row.Key, &mut Strings, &mut Seen));

		Message.push(Intern(&Row.Message, &mut Strings, &mut Seen));

		Comment.push(Intern(&Row.Comment, &mut Strings, &mut Seen));
	}

	let Message_Key_Columns: Vec<u16> = Message_Keys
		.iter()
		.map(|Key| Intern(*Key, &mut Strings, &mut Seen))
		.collect();

	Out.push_str("/// The shared NLS string pool; index 0 is the empty string.\nconst STRINGS:&[&str] = &[\n");

	let Pool: Vec<String> =
		Strings.iter().map(|Value| Rust_String(Value)).collect();

	Push_Packed(&mut Out, &Pool);

	Out.push_str("];\n\n");

	for (Name, Values) in [
		("EXTENSION", &Extension),
		("LOCALE", &Locale),
		("KEY", &Key),
		("MESSAGE", &Message),
		("COMMENT", &Comment),
	] {
		let Tokens: Vec<String> =
			Values.iter().map(|Value| Value.to_string()).collect();

		let _ = write!(Out, "const {Name}:&[u16] = &[\n");

		Push_Packed(&mut Out, &Tokens);

		Out.push_str("];\n\n");
	}

	Out.push_str("const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	Out.push_str("const fn Build_Rows() -> [Row; KEY_COUNT] {\n\tlet mut Rows: [Row; KEY_COUNT] = [Row {\n\t\tExtension: \"\",\n\t\tLocale: \"\",\n\t\tKey: \"\",\n\t\tMessage: \"\",\n\t\tComment: \"\",\n\t}; KEY_COUNT];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < KEY_COUNT {\n\t\tRows[Index] = Row {\n\t\t\tExtension: Text(STRINGS, EXTENSION, Index),\n\t\t\tLocale: Text(STRINGS, LOCALE, Index),\n\t\t\tKey: Text(STRINGS, KEY, Index),\n\t\t\tMessage: Text(STRINGS, MESSAGE, Index),\n\t\t\tComment: Text(STRINGS, COMMENT, Index),\n\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n\n");

	Out.push_str("/// Every upstream extension manifest NLS message, sorted by extension, locale and key.\npub const ROWS:&[Row] = &Build_Rows();\n\n");

	Out.push_str(
		"/// One validated extension manifest NLS message key.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]\npub struct Message_Key(pub &'static str);\n\nimpl Message_Key {\n\t/// The key text.\n\tpub fn As_Str(self) -> &'static str { self.0 }\n}\n\n",
	);

	let _ = writeln!(
		Out,
		"/// Packed column MESSAGE_KEY in sorted key order.\nconst MESSAGE_KEY:&[u16] = &["
	);

	Push_Column(&mut Out, &Message_Key_Columns);

	Out.push_str("];\n\n");

	let Message_Key_Count = Message_Keys.len();

	let _ = writeln!(
		Out,
		"const fn Build_Message_Keys() -> [&'static str; {Message_Key_Count}] {{\n\tlet mut Rows = [\"\"; {Message_Key_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Message_Key_Count} {{\n\t\tRows[Index] = STRINGS[MESSAGE_KEY[Index] as usize];\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Out.push_str("/// Every distinct message key across the pinned extension bundles, sorted.\npub const MESSAGE_KEYS:&[&str] = &Build_Message_Keys();\n\n");

	Out.push_str(
		"/// The typed key for one key text, or `None` when no pinned bundle uses it.\npub fn Find_Message_Key(Text:&str) -> Option<Message_Key> {\n\tmatch MESSAGE_KEYS.binary_search(&Text) {\n\t\tOk(Index) => Some(Message_Key(MESSAGE_KEYS[Index])),\n\n\t\tErr(_) => None,\n\t}\n}\n\n",
	);

	Out.push_str(
		"/// The default-locale message for one extension directory and typed key.\npub fn Find_Default_Message(Extension:&str, Key: Message_Key) -> Option<&'static str> {\n\tROWS\n\t\t.iter()\n\t\t.find(|Each| Each.Extension == Extension && Each.Locale == \"default\" && Each.Key == Key.0)\n\t\t.map(|Each| Each.Message)\n}\n\n",
	);

	Out.push_str(
		"/// The message for one extension directory, locale (or `default`) and typed key.\npub fn Find_Package_Message(Extension:&str, Locale:&str, Key: Message_Key) -> Option<&'static str> {\n\tROWS\n\t\t.iter()\n\t\t.find(|Each| Each.Extension == Extension && Each.Locale == Locale && Each.Key == Key.0)\n\t\t.map(|Each| Each.Message)\n}\n",
	);

	Out
}

/// Render the Rust locale registry projection.
pub fn Render_Rust_Locales(Derived: &Output) -> String {
	let mut Out = String::from(
		"//! # Common::Generated::NLS::Locales: generated locale registry\n\
//!\n\
//! ## Contract\n\
//!\n\
//! - `SCHEMA`, `DIGEST`, `UPSTREAM_LOCALE_COUNT` and `LABEL_COUNT`: schema tag,\n\
//!   canonical row digest and row counts.\n\
//! - `UPSTREAM_LOCALES`: upstream `build/lib/i18n.ts` locale rows in source\n\
//!   order; `Find_Upstream_Locale(ID)` matches one id case-insensitively.\n\
//! - `LOCALE_LABELS`: authored display-label rows sorted by alias;\n\
//!   `Find_Locale_Label(ID)` matches one alias case-insensitively.\n\
//!\n\
//! ## Limits\n\
//!\n\
//! - Data only; `Common::Localization::Resolver` owns runtime locale-label\n\
//!   resolution and bundle fallback over these rows.\n\
//! - Generated; edit the pinned upstream locale registry or the authored\n\
//!   `LocaleLabels` rows and regenerate with\n\
//!   `cargo run -q -p Maintain -- Derivations Emit --Only tools.nls`.\n",
	);

	Out.push_str(&Preamble(
		&Derived.Digest,
		"Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts + Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs",
		LOCALE_SCHEMA,
	));

	Out.push_str("/// Schema tag of the generated locale registry.\n");

	let _ = write!(
		Out,
		"pub const SCHEMA:&str = {};\n\n",
		Rust_String(LOCALE_SCHEMA)
	);

	Out.push_str("/// SHA-256 of the canonical typed rows.\n");

	let _ = write!(
		Out,
		"pub const DIGEST:&str = {};\n\n",
		Rust_String(&Derived.Digest)
	);

	Out.push_str("/// Number of upstream build locale rows.\n");

	let _ = write!(
		Out,
		"pub const UPSTREAM_LOCALE_COUNT:usize = {};\n\n",
		Derived.Locales.len()
	);

	Out.push_str("/// Number of authored locale display-label aliases.\n");

	let _ = write!(
		Out,
		"pub const LABEL_COUNT:usize = {};\n\n",
		Derived.Labels.len()
	);

	Out.push_str(
		"/// One upstream build locale row from `build/lib/i18n.ts`.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Upstream_Locale {\n\tpub ID:&'static str,\n\tpub Folder:&'static str,\n\tpub Translation:&'static str,\n\tpub Default:bool,\n}\n\n",
	);

	Out.push_str(
		"/// One authored locale display-label alias.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Locale_Label {\n\tpub Alias:&'static str,\n\tpub Label:&'static str,\n}\n\n",
	);

	let mut Strings: Vec<String> = Vec::new();

	let mut Seen: BBTreeMap<String, u16> = BBTreeMap::new();

	let mut Locale_ID: Vec<u16> = Vec::with_capacity(Derived.Locales.len());

	let mut Locale_Folder: Vec<u16> = Vec::with_capacity(Derived.Locales.len());

	let mut Locale_Translation: Vec<u16> =
		Vec::with_capacity(Derived.Locales.len());

	let mut Locale_Default: Vec<u8> = Vec::with_capacity(Derived.Locales.len());

	for Row in &Derived.Locales {
		Locale_ID.push(Intern(&Row.ID, &mut Strings, &mut Seen));

		Locale_Folder.push(Intern(&Row.Folder, &mut Strings, &mut Seen));

		Locale_Translation.push(Intern(
			&Row.Translation,
			&mut Strings,
			&mut Seen,
		));

		Locale_Default.push(match Row.Default {
			true => 1,

			false => 0,
		});
	}

	let mut Label_Alias: Vec<u16> = Vec::with_capacity(Derived.Labels.len());

	let mut Label_Label: Vec<u16> = Vec::with_capacity(Derived.Labels.len());

	for Row in &Derived.Labels {
		Label_Alias.push(Intern(&Row.Alias, &mut Strings, &mut Seen));

		Label_Label.push(Intern(&Row.Label, &mut Strings, &mut Seen));
	}

	Out.push_str(
		"/// Shared locale string pool.\nconst STRINGS:&[&str] = &[\n",
	);

	for Value in &Strings {
		let _ = writeln!(Out, "\t{},", Rust_String(Value));
	}

	Out.push_str("];\n\n");

	for (Name, Values) in [
		("LOCALE_ID", &Locale_ID),
		("LOCALE_FOLDER", &Locale_Folder),
		("LOCALE_TRANSLATION", &Locale_Translation),
	] {
		let _ = writeln!(
			Out,
			"/// Packed column {Name} in row order.\nconst {Name}:&[u16] = &["
		);

		Push_Column(&mut Out, Values);

		Out.push_str("];\n\n");
	}

	let _ = writeln!(
		Out,
		"/// Packed column LOCALE_DEFAULT in row order.\nconst LOCALE_DEFAULT:&[u8] = &["
	);

	Push_Column(&mut Out, &Locale_Default);

	Out.push_str("];\n\n");

	for (Name, Values) in
		[("LABEL_ALIAS", &Label_Alias), ("LABEL_LABEL", &Label_Label)]
	{
		let _ = writeln!(
			Out,
			"/// Packed column {Name} in row order.\nconst {Name}:&[u16] = &["
		);

		Push_Column(&mut Out, Values);

		Out.push_str("];\n\n");
	}

	Out.push_str("const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let Locale_Count = Derived.Locales.len();

	let _ = writeln!(
		Out,
		"const fn Build_Upstream_Locales() -> [Upstream_Locale; {Locale_Count}] {{\n\tlet mut Rows:[Upstream_Locale; {Locale_Count}] = [Upstream_Locale {{\n\t\tID:\"\",\n\t\tFolder:\"\",\n\t\tTranslation:\"\",\n\t\tDefault:false,\n\t}}; {Locale_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Locale_Count} {{\n\t\tRows[Index] = Upstream_Locale {{\n\t\t\tID:Text(STRINGS, LOCALE_ID, Index),\n\t\t\tFolder:Text(STRINGS, LOCALE_FOLDER, Index),\n\t\t\tTranslation:Text(STRINGS, LOCALE_TRANSLATION, Index),\n\t\t\tDefault:LOCALE_DEFAULT[Index] != 0,\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Out.push_str("/// Upstream build locale rows in source order.\npub const UPSTREAM_LOCALES:&[Upstream_Locale] = &Build_Upstream_Locales();\n\n");

	let Label_Count = Derived.Labels.len();

	let _ = writeln!(
		Out,
		"const fn Build_Locale_Labels() -> [Locale_Label; {Label_Count}] {{\n\tlet mut Rows:[Locale_Label; {Label_Count}] = [Locale_Label {{\n\t\tAlias:\"\",\n\t\tLabel:\"\",\n\t}}; {Label_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Label_Count} {{\n\t\tRows[Index] = Locale_Label {{\n\t\t\tAlias:Text(STRINGS, LABEL_ALIAS, Index),\n\t\t\tLabel:Text(STRINGS, LABEL_LABEL, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Out.push_str("/// Authored locale display-label rows, sorted by alias.\npub const LOCALE_LABELS:&[Locale_Label] = &Build_Locale_Labels();\n\n");

	Out.push_str("/// The upstream build locale row for one id, case-insensitive.\npub fn Find_Upstream_Locale(ID:&str) -> Option<&'static Upstream_Locale> {\n\tUPSTREAM_LOCALES\n\t\t.iter()\n\t\t.find(|Each| Each.ID.eq_ignore_ascii_case(ID))\n}\n\n");

	Out.push_str("/// The display label for one locale identifier alias, case-insensitive.\npub fn Find_Locale_Label(ID:&str) -> Option<&'static str> {\n\tLOCALE_LABELS\n\t\t.iter()\n\t\t.find(|Each| Each.Alias.eq_ignore_ascii_case(ID))\n\t\t.map(|Each| Each.Label)\n}\n");

	Out
}

/// Append one packed column, sixteen values per line.
fn Push_Column<T: std::fmt::Display>(Out: &mut String, Values: &[T]) {
	for Chunk in Values.chunks(16) {
		let Line: Vec<String> =
			Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Out, "\t{},", Line.join(", "));
	}
}

/// Render the TypeScript extension manifest NLS bundle projection.
pub fn Render_TypeScript_Package_Bundles(Derived: &Output) -> String {
	let (Extensions, Bundles) = Bundle_Counts(&Derived.Packages);

	let Message_Keys = Distinct_Message_Keys(&Derived.Packages);

	let mut Out = Preamble(
		&Derived.Digest,
		"Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls*.json",
		PACKAGE_SCHEMA,
	);

	if Out.ends_with("\n\n") {
		Out.pop();
	}

	Out.push_str("/**\n * # Sky/Source/Generated/NLS/PackageBundles.ts: generated pinned extension manifest NLS message bundle table\n *\n * @module Generated/NLS/PackageBundles\n *\n * ## Contract\n *\n * - Generated by Maintain Tools NLS (v1) from Dependency/Microsoft/Dependency/Editor/extensions/*/package.nls*.json; do not edit by hand (regenerate with `cargo run -q -p Maintain -- Derivations Emit --Only tools.nls`).\n * - `PACKAGE_NLS_SCHEMA`, `PACKAGE_NLS_DIGEST`, `PACKAGE_NLS_EXTENSION_COUNT`, `PACKAGE_NLS_BUNDLE_COUNT`, `PACKAGE_NLS_KEY_COUNT` and `PACKAGE_NLS_MESSAGE_KEY_COUNT`: schema tag, canonical digest and row counts.\n * - `PackageNLSRow` and `PACKAGE_NLS_ROWS`: every pinned extension manifest NLS message (Extension, Locale, Key, Message, Comment), decoded from a shared string pool and packed rows; `PACKAGE_NLS_KEYS`/`PackageNLSKey` are the sorted distinct message keys.\n * - `FindPackageNLSKey(Text)`, `FindDefaultPackageMessage(Extension, Key)` and `FindPackageMessage(Extension, Locale, Key)` look up keys and messages by binary search.\n *\n * ## Limits\n *\n * - Data only; runtime bundle selection, placeholder formatting and locale fallback stay with the localization resolver.\n */\n\n");

	Out.push_str(
		"/** Schema tag of the generated extension manifest NLS bundle table. */\n",
	);

	let _ = write!(
		Out,
		"export const PACKAGE_NLS_SCHEMA: string = {};\n\n",
		TypeScript_String(PACKAGE_SCHEMA)
	);

	Out.push_str("/** SHA-256 of the canonical typed rows. */\n");

	let _ = write!(
		Out,
		"export const PACKAGE_NLS_DIGEST: string = {};\n\n",
		TypeScript_String(&Derived.Digest)
	);

	Out.push_str(
		"/** Number of extensions with a pinned manifest NLS bundle. */\n",
	);

	let _ = write!(
		Out,
		"export const PACKAGE_NLS_EXTENSION_COUNT: number = {Extensions};\n\n"
	);

	Out.push_str(
		"/** Number of pinned extension bundles (extension x locale). */\n",
	);

	let _ = write!(
		Out,
		"export const PACKAGE_NLS_BUNDLE_COUNT: number = {Bundles};\n\n"
	);

	Out.push_str("/** Number of pinned extension manifest NLS messages. */\n");

	let _ = write!(
		Out,
		"export const PACKAGE_NLS_KEY_COUNT: number = {};\n\n",
		Derived.Packages.len()
	);

	Out.push_str(
		"/** Number of distinct message keys across the pinned extension bundles. */\n",
	);

	let _ = write!(
		Out,
		"export const PACKAGE_NLS_MESSAGE_KEY_COUNT: number = {};\n\n",
		Message_Keys.len()
	);

	Out.push_str("/** One upstream extension manifest NLS message. */\nexport type PackageNLSRow = {\n\treadonly Extension: string;\n\treadonly Locale: string;\n\treadonly Key: string;\n\treadonly Message: string;\n\treadonly Comment: string;\n};\n\n");

	let mut Strings: Vec<String> = vec![String::new()];

	let mut Seen: BBTreeMap<String, u16> = BBTreeMap::new();

	Seen.insert(String::new(), 0);

	let mut Key_Index: BBTreeMap<&str, u16> = BBTreeMap::new();

	for (Index, Key) in Message_Keys.iter().enumerate() {
		let Key_Value = u16::try_from(Index).unwrap_or_else(|_| {
			panic!("NLS package key pool exceeds u16::MAX entries")
		});

		Key_Index.insert(*Key, Key_Value);
	}

	let mut Extensions: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Locales: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Keys: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Messages: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	let mut Comments: Vec<u16> = Vec::with_capacity(Derived.Packages.len());

	for Row in &Derived.Packages {
		Extensions.push(Intern(&Row.Extension, &mut Strings, &mut Seen));

		Locales.push(Intern(&Row.Locale, &mut Strings, &mut Seen));

		Keys.push(*Key_Index.get(Row.Key.as_str()).unwrap_or_else(|| {
			panic!("NLS package key is missing from PACKAGE_NLS_KEYS")
		}));

		Messages.push(Intern(&Row.Message, &mut Strings, &mut Seen));

		Comments.push(Intern(&Row.Comment, &mut Strings, &mut Seen));
	}

	Out.push_str("const PackageNLSStrings = [\n");

	for Value in &Strings {
		let _ = write!(Out, "\t{},\n", TypeScript_String(Value));
	}

	Out.push_str("] as const;\n\n");

	Out.push_str("/** Every distinct message key across the pinned extension bundles, sorted. */\nexport const PACKAGE_NLS_KEYS = [\n");

	for Key in &Message_Keys {
		let _ = write!(Out, "\t{},\n", TypeScript_String(Key));
	}

	Out.push_str("] as const;\n\n");

	Out.push_str("/** One validated extension manifest NLS message key. */\nexport type PackageNLSKey = (typeof PACKAGE_NLS_KEYS)[number];\n\n");

	Out.push_str("type PackageNLSRowValues = readonly [\n\tExtension: number,\n\tLocale: number,\n\tKey: number,\n\tMessage: number,\n\tComment: number,\n];\n\n");

	Out.push_str(
		"const PackageNLSRowValues: readonly PackageNLSRowValues[] = [\n",
	);

	let mut Rows: Vec<String> = Vec::with_capacity(Derived.Packages.len());

	for Index in 0..Derived.Packages.len() {
		Rows.push(format!(
			"[{}, {}, {}, {}, {}]",
			Extensions[Index],
			Locales[Index],
			Keys[Index],
			Messages[Index],
			Comments[Index]
		));
	}

	Push_Packed(&mut Out, &Rows);

	Out.push_str("];\n\n");

	Out.push_str("const DecodePackageNLSRow = (Values: PackageNLSRowValues): PackageNLSRow => {\n\tconst [Extension, Locale, Key, Message, Comment] = Values;\n\n\treturn {\n\t\tExtension: PackageNLSStrings[Extension]!,\n\t\tLocale: PackageNLSStrings[Locale]!,\n\t\tKey: PACKAGE_NLS_KEYS[Key]!,\n\t\tMessage: PackageNLSStrings[Message]!,\n\t\tComment: PackageNLSStrings[Comment]!,\n\t};\n};\n\n");

	Out.push_str("/** Every upstream extension manifest NLS message, sorted by extension, locale and key. */\nexport const PACKAGE_NLS_ROWS: readonly PackageNLSRow[] = PackageNLSRowValues.map(DecodePackageNLSRow);\n\n");

	Out.push_str("/** The typed key for one key text, or `undefined` when no pinned bundle uses it. */\nexport function FindPackageNLSKey(Text: string): PackageNLSKey | undefined {\n\tlet Low = 0;\n\tlet High = PACKAGE_NLS_KEYS.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >>> 1;\n\t\tconst Current = PACKAGE_NLS_KEYS[Middle]!;\n\t\tif (Current === Text) return Current;\n\t\tif (Current < Text) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn undefined;\n}\n\n");

	Out.push_str("const FindPackageRow = (Extension: string, Locale: string, Key: PackageNLSKey): PackageNLSRow | undefined => {\n\tlet Low = 0;\n\tlet High = PACKAGE_NLS_ROWS.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >>> 1;\n\t\tconst Row = PACKAGE_NLS_ROWS[Middle]!;\n\t\tconst Comparison = Row.Extension !== Extension ? (Row.Extension < Extension ? -1 : 1) : Row.Locale !== Locale ? (Row.Locale < Locale ? -1 : 1) : Row.Key === Key ? 0 : (Row.Key < Key ? -1 : 1);\n\t\tif (Comparison === 0) return Row;\n\t\tif (Comparison < 0) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn undefined;\n};\n\n");

	Out.push_str("/** The default-locale message for one extension directory and typed key. */\nexport function FindDefaultPackageMessage(\n\tExtension: string,\n\tKey: PackageNLSKey,\n): string | undefined {\n\treturn FindPackageRow(Extension, \"default\", Key)?.Message;\n}\n\n");

	Out.push_str("/** The message for one extension directory, locale (or `default`) and typed key. */\nexport function FindPackageMessage(\n\tExtension: string,\n\tLocale: string,\n\tKey: PackageNLSKey,\n): string | undefined {\n\treturn FindPackageRow(Extension, Locale, Key)?.Message;\n}\n");

	Out
}

/// Render the TypeScript locale registry projection.
pub fn Render_TypeScript_Locales(Derived: &Output) -> String {
	let mut Out = Preamble(
		&Derived.Digest,
		"Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts + Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs",
		LOCALE_SCHEMA,
	);

	if Out.ends_with("\n\n") {
		Out.pop();
	}

	Out.push_str("/**\n * # Sky/Source/Generated/NLS/Locales.ts: generated locale registry projection with upstream locales and display-label aliases\n *\n * @module Generated/NLS/Locales\n *\n * ## Contract\n *\n * - Generated by Maintain Tools NLS (v1) from Dependency/Microsoft/Dependency/Editor/build/lib/i18n.ts and Element/Common/Configuration/Source/Workbench/Localization/LocaleLabels.rs; do not edit by hand (regenerate with `cargo run -q -p Maintain -- Derivations Emit --Only tools.nls`).\n * - `NLS_LOCALE_SCHEMA`, `NLS_LOCALE_DIGEST`, `NLS_UPSTREAM_LOCALE_COUNT` and `NLS_LOCALE_LABEL_COUNT`: schema tag, canonical row digest and row counts.\n * - `NLS_UPSTREAM_LOCALES` (`UpstreamLocale`: ID, Folder, Translation, Default) and `NLS_LOCALE_LABELS` (`LocaleLabel`: Alias, Label) in source/sorted order.\n * - `FindUpstreamLocale(ID)` and `FindLocaleLabel(ID)` look up one row case-insensitively.\n *\n * ## Limits\n *\n * - Data only; `Common::Localization::Resolver` owns runtime locale selection, placeholder resolution and fallback over these rows.\n */\n\n");

	Out.push_str("/** Schema tag of the generated locale registry. */\n");

	let _ = write!(
		Out,
		"export const NLS_LOCALE_SCHEMA: string = {};\n\n",
		TypeScript_String(LOCALE_SCHEMA)
	);

	Out.push_str("/** SHA-256 of the canonical typed rows. */\n");

	let _ = write!(
		Out,
		"export const NLS_LOCALE_DIGEST: string = {};\n\n",
		TypeScript_String(&Derived.Digest)
	);

	Out.push_str("/** Number of upstream build locale rows. */\n");

	let _ = write!(
		Out,
		"export const NLS_UPSTREAM_LOCALE_COUNT: number = {};\n\n",
		Derived.Locales.len()
	);

	Out.push_str("/** Number of authored locale display-label aliases. */\n");

	let _ = write!(
		Out,
		"export const NLS_LOCALE_LABEL_COUNT: number = {};\n\n",
		Derived.Labels.len()
	);

	Out.push_str(
		"/** One upstream build locale row from `build/lib/i18n.ts`. */\nexport type UpstreamLocale = {\n\treadonly ID: string;\n\treadonly Folder: string;\n\treadonly Translation: string;\n\treadonly Default: boolean;\n};\n\n",
	);

	Out.push_str("type UpstreamLocaleRowValues = readonly [\n\tID: string,\n\tFolder: string,\n\tTranslation: string,\n\tDefault: boolean,\n];\n\n");

	Out.push_str(
		"const UpstreamLocaleRowValues: readonly UpstreamLocaleRowValues[] = [\n",
	);

	for Row in &Derived.Locales {
		let _ = write!(
			Out,
			"\t[{}, {}, {}, {}],\n",
			TypeScript_String(&Row.ID),
			TypeScript_String(&Row.Folder),
			TypeScript_String(&Row.Translation),
			match Row.Default {
				true => "true",

				false => "false",
			},
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Upstream build locale rows in source order. */\n");

	Out.push_str("export const NLS_UPSTREAM_LOCALES: readonly UpstreamLocale[] = UpstreamLocaleRowValues.map(\n\t([ID, Folder, Translation, Default]): UpstreamLocale => ({ ID, Folder, Translation, Default }),\n);\n\n");

	Out.push_str(
		"/** One authored locale display-label alias. */\nexport type LocaleLabel = {\n\treadonly Alias: string;\n\treadonly Label: string;\n};\n\n",
	);

	Out.push_str(
		"type LocaleLabelRowValues = readonly [Alias: string, Label: string];\n\n",
	);

	Out.push_str(
		"const LocaleLabelRowValues: readonly LocaleLabelRowValues[] = [\n",
	);

	for Row in &Derived.Labels {
		let _ = write!(
			Out,
			"\t[{}, {}],\n",
			TypeScript_String(&Row.Alias),
			TypeScript_String(&Row.Label),
		);
	}

	Out.push_str("];\n\n");

	Out.push_str(
		"/** Authored locale display-label rows, sorted by alias. */\n",
	);

	Out.push_str("export const NLS_LOCALE_LABELS: readonly LocaleLabel[] = LocaleLabelRowValues.map(\n\t([Alias, Label]): LocaleLabel => ({ Alias, Label }),\n);\n\n");

	Out.push_str(
		"/** The upstream build locale row for one id, case-insensitive. */\nexport function FindUpstreamLocale(ID: string): UpstreamLocale | undefined {\n\tconst Normalized = ID.toLowerCase();\n\treturn NLS_UPSTREAM_LOCALES.find(\n\t\t(Row) => Row.ID.toLowerCase() === Normalized,\n\t);\n}\n\n",
	);

	Out.push_str(
		"/** The display label for one locale identifier alias, case-insensitive. */\nexport function FindLocaleLabel(ID: string): string | undefined {\n\tconst Normalized = ID.toLowerCase();\n\treturn NLS_LOCALE_LABELS.find(\n\t\t(Row) => Row.Alias.toLowerCase() === Normalized,\n\t)?.Label;\n}\n",
	);

	Out
}

/// Intern one string into the shared NLS pool and return its `u16` index.
fn Intern(
	Value: &str,

	Strings: &mut Vec<String>,

	Seen: &mut BBTreeMap<String, u16>,
) -> u16 {
	if let Some(Index) = Seen.get(Value) {
		return *Index;
	}

	let Index = u16::try_from(Strings.len()).unwrap_or_else(|_| {
		panic!("NLS package bundle string pool exceeds u16::MAX entries")
	});

	Strings.push(Value.to_string());

	Seen.insert(Value.to_string(), Index);

	Index
}

/// Append greedily packed tokens, one line per ~100 columns.
fn Push_Packed(Out: &mut String, Tokens: &[String]) {
	let mut Line = String::from("\t");

	for Token in Tokens {
		if Line.len() > 1 && Line.len() + Token.len() + 2 > 100 {
			Out.push_str(&Line);

			Out.push('\n');

			Line = String::from("\t");
		}

		Line.push_str(Token);

		Line.push_str(", ");
	}

	if Line.len() > 1 {
		Out.push_str(&Line);

		Out.push('\n');
	}
}

use std::fmt::Write as _;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Syntactic::TypeScript::{
	Oxc::Ast::ast::{
		ArrayExpressionElement,
		BindingPattern,
		Expression,
		ObjectPropertyKind,
		PropertyKey,
		VariableDeclarator,
	},
	Traverse::Visit,
};
use Common::Localization::LocaleLabels::LOCALE_LABELS;
