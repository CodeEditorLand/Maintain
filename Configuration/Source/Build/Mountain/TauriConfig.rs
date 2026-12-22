//! # Build::Mountain::TauriConfig: Mountain's Tauri values from Rest's facts
//!
//! ## Contract
//!
//! - `EmitTauriConfig(&mut Build) -> Result<(), Box<dyn std::error::Error>>`:
//!   read `../Rest/Generated/Fact/tauriConfig.json` (Rest's compile-time
//!   reflection of `Element/Mountain/tauri.conf.json`) and write
//!   `Configuration/Source/Generated/TauriConfig.rs` with the named consts
//!   Mountain reads.
//! - `Fn(At:&Path) -> Result<String, String>`: render that module text; every
//!   const carries its upstream `<file>:<line>` origin as its doc comment.
//! - `MUST` keep the upstream values out of this file: only the fact path and
//!   the key-to-const selectors are literals (mechanism: the join over the
//!   shared `Common::TauriConfig::Row::Row`).
//! - `MUST` keep the existing generated file and warn when the fact is absent
//!   (mechanism: early return when `Facts` is not a file).
//! - Refuses a fact file that cannot be read or parsed or a selected key that
//!   is absent or not a string (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not infer values itself; Rest owns the config scan.
//! - Does not create directories or read the generated file; Mountain's
//!   consumers compile it in.

use super::*;

/// The upstream fact Rest writes for Mountain's Tauri configuration.
const Facts:&str = "../Rest/Generated/Fact/tauriConfig.json";

/// The generated file in `Generated()`.
const File:&str = "TauriConfig.rs";

/// The selected dotted key and the Rust const name it is emitted as.
const Selected:&[(&str, &str)] = &[
	("identifier", "Identifier"),

	("productName", "ProductName"),

	("version", "Version"),

	("bundle.externalBin[0]", "ExternalBinNode"),
];

/// Emit `Generated/TauriConfig.rs` from Rest's Tauri config fact.
///
/// # Errors
///
/// Returns an error when the fact cannot be read or parsed or the generated
/// file cannot be written.
pub(super) fn EmitTauriConfig(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {

	Directives.Watch(Facts);

	if !Path::new(Facts).is_file() {
		println!(
			"cargo:warning=Tauri config facts absent ({}); reusing \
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
/// naming a selected key that the fact does not carry or that is not a
/// string.
pub(super) fn Fn(At:&Path) -> Result<String, String> {

	let Text = std::fs::read_to_string(At)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let mut Parsed:Vec<Common::TauriConfig::Row::Row> =
		serde_json::from_str(&Text)
			.map_err(|Each| format!("{}: {Each}", At.display()))?;

	// Rest walks the config in document order; sort so a duplicated key
	// always resolves to the same row.
	Parsed.sort_by(|A, B| A.Key.cmp(&B.Key).then(A.Origin.cmp(&B.Origin)));

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(
		"// Tauri configuration values derived by Maintain Build Mountain from \
		 Rest's",
	);

	Out.Line("// tauriConfig fact.");

	for (Key, Name) in Selected {
		let Row = Find(&Parsed, Key, At)?;

		if Row.Kind != "string" {
			return Err(format!(
				"{}: {Key} is {} not string",

				At.display(),

				Row.Kind
			));
		}

		Out.Line(&Hosted::Rust::Blank::Fn());

		Out.Line(&Hosted::Rust::Doc::Fn(&format!("`{Key}` ({}).", Row.Origin)));

		Out.Line(&format!(
			"pub const {Name}:&str = {};",

			Hosted::Rust::Quote::Fn(&Row.Value)
		));
	}

	Ok(Out.Finish())
}

/// Find one selected key in the parsed fact rows.
fn Find<'a>(
	Parsed:&'a [Common::TauriConfig::Row::Row],

	Key:&str,

	At:&Path,
) -> Result<&'a Common::TauriConfig::Row::Row, String> {

	Parsed.iter().find(|Each| Each.Key == Key).ok_or_else(|| {
		format!("{}: {Key} is not in the Tauri config fact", At.display())
	})
}
