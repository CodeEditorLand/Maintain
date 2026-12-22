//! # Build::Mountain::Constants: Mountain's upstream constants from Rest's facts
//!
//! ## Contract
//!
//! - `EmitConstants(&mut Build) -> Result<(), Box<dyn std::error::Error>>`:
//!   read `../Rest/Generated/Fact/constants.json` (Rest's compile-time
//!   reflection of `Fact::Constants`' pointer list) and write
//!   `Configuration/Source/Generated/Constants.rs` with the named consts
//!   Mountain reads.
//! - `Fn(At:&Path) -> Result<String, String>`: render that module text; every
//!   const carries its upstream `<file>:<line>` origin as its doc comment.
//! - `MUST` keep the upstream values out of this file: only the fact path and
//!   the symbol-to-const selectors are literals (mechanism: the join over
//!   `Row`).
//! - `MUST` keep the existing generated file and warn when the fact is absent
//!   (mechanism: early return when `Facts` is not a file).
//! - Refuses a fact file that cannot be read or parsed or a selected symbol
//!   that is absent (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not infer values itself; Rest owns the upstream scan.
//! - Does not create directories or read the generated file; Mountain's
//!   consumers compile it in.

use super::*;

/// The upstream fact Rest writes for the mirrored constants.
const Facts:&str = "../Rest/Generated/Fact/constants.json";

/// The generated file in `Generated()`.
const File:&str = "Constants.rs";

/// The selected upstream symbol and the Rust const name it is emitted as.
const Selected:&[(&str, &str)] = &[
	("MANAGED_SETTINGS_MACOS_FILE_PATH", "ManagedSettingsMacOS"),

	("MANAGED_SETTINGS_LINUX_FILE_PATH", "ManagedSettingsLinux"),

	("MANAGED_SETTINGS_WINDOWS_DIR", "ManagedSettingsWindowsVendor"),

	("FOLDER_CONFIG_FOLDER_NAME", "FolderConfigFolderName"),

	("FOLDER_SETTINGS_NAME", "FolderSettingsName"),

	("FOLDER_SETTINGS_PATH", "FolderSettingsPath"),

	("EXTENSIONS_CONFIG", "ExtensionsConfig"),

	("DISABLED_EXTENSIONS_STORAGE_PATH", "DisabledExtensionsStoragePath"),

	("ENABLED_EXTENSIONS_STORAGE_PATH", "EnabledExtensionsStoragePath"),
];

/// The upstream symbol whose basename names the managed-settings file.
const ManagedSettingsPathSymbol:&str = "MANAGED_SETTINGS_MACOS_FILE_PATH";

/// The Rust const emitted from that basename.
const ManagedSettingsFileNameConst:&str = "ManagedSettingsFileName";

/// One row of Rest's constants fact.
#[derive(Debug, Clone, serde::Deserialize)]
struct Row {

	/// The upstream constant name.
	Name:String,

	/// The resolved string value.
	Value:String,

	/// The pointer's file suffix the constant comes from.
	Family:String,

	/// The upstream `<file>:<line>` pointer.
	Origin:String,
}

/// Emit `Generated/Constants.rs` from Rest's constants fact.
///
/// # Errors
///
/// Returns an error when the fact cannot be read or parsed or the generated
/// file cannot be written.
pub(super) fn EmitConstants(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {

	Directives.Watch(Facts);

	if !Path::new(Facts).is_file() {
		println!(
			"cargo:warning=constants facts absent ({}); reusing \
			 existing {File}",
			Facts
		);

		return Ok(());
	}

	let Text = Fn(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Out(File, &Text)
}

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed, or
/// naming a selected symbol that the fact does not carry.
pub(super) fn Fn(At:&Path) -> Result<String, String> {

	let Text = std::fs::read_to_string(At)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let mut Parsed:Vec<Row> = serde_json::from_str(&Text)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	// Rest merges per-file scans in walk order; sort so a duplicated symbol
	// (e.g. FOLDER_SETTINGS_PATH in configuration.ts and preferences.ts)
	// always resolves to the same row.
	Parsed.sort_by(|A, B| A.Name.cmp(&B.Name).then(A.Origin.cmp(&B.Origin)));

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(
		"// Upstream constants derived by Maintain Build Mountain from \
		 Rest's",
	);

	Out.Line("// constants fact.");

	for (Symbol, Name) in Selected {
		let Row = Find(&Parsed, Symbol, At)?;

		Out.Line(&Hosted::Rust::Blank::Fn());

		Out.Line(&Hosted::Rust::Doc::Fn(&format!(
			"`{Symbol}` from `{}` ({}).",

			Row.Family, Row.Origin
		)));

		Out.Line(&format!(
			"pub const {Name}:&str = {};",

			Hosted::Rust::Quote::Fn(&Row.Value)
		));
	}

	let PathRow = Find(&Parsed, ManagedSettingsPathSymbol, At)?;

	let FileName =
		PathRow.Value.rsplit(['/', '\\']).next().unwrap_or(&PathRow.Value);

	Out.Line(&Hosted::Rust::Blank::Fn());

	Out.Line(&Hosted::Rust::Doc::Fn(&format!(
		"Basename of `{ManagedSettingsPathSymbol}` ({}).",

		PathRow.Origin
	)));

	Out.Line(&format!(
		"pub const {ManagedSettingsFileNameConst}:&str = {};",

		Hosted::Rust::Quote::Fn(FileName)
	));

	Ok(Out.Finish())
}

/// Find one selected symbol in the parsed fact rows.
fn Find<'a>(
	Parsed:&'a [Row],

	Symbol:&str,

	At:&Path,
) -> Result<&'a Row, String> {

	Parsed.iter().find(|Each| Each.Name == Symbol).ok_or_else(|| {
		format!("{}: {Symbol} is not in the constants fact", At.display())
	})
}
