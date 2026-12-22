//! # Build::Mountain::Lifecycle: Mountain's lifecycle phases from Rest's facts
//!
//! ## Contract
//!
//! - `EmitLifecycle(&mut Build) -> Result<(), Box<dyn std::error::Error>>`:
//!   read `../Rest/Generated/Fact/lifecyclePhase.json` (Rest's compile-time
//!   reflection of VS Code's `LifecyclePhase` enum) and write
//!   `Configuration/Source/Generated/Lifecycle.rs` with the named `u8` consts
//!   Mountain reads.
//! - `Fn(At:&Path) -> Result<String, String>`: render that module text; every
//!   const carries its upstream `<file>:<line>` origin as its doc comment.
//! - `MUST` keep the upstream values out of this file: only the fact path and
//!   the symbol selectors are literals (mechanism: the join over `Row`).
//! - `MUST` keep the existing generated file and warn when the fact is absent
//!   (mechanism: early return when `Facts` is not a file).
//! - Refuses a fact file that cannot be read or parsed, a selected symbol that
//!   is absent or a value outside `u8` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not infer values itself; Rest owns the upstream scan.
//! - Does not create directories or read the generated file; Mountain's
//!   consumers compile it in.

use super::*;

/// The upstream fact Rest writes for VS Code's lifecycle phases.
const Facts:&str = "../Rest/Generated/Fact/lifecyclePhase.json";

/// The generated file in `Generated()`.
const File:&str = "Lifecycle.rs";

/// The selected upstream phase symbols, in declaration order.
const Selected:&[&str] = &["Starting", "Ready", "Restored", "Eventually"];

/// One row of Rest's lifecyclePhase fact.
#[derive(Debug, Clone, serde::Deserialize)]
struct Row {

	/// The upstream enum member name.
	Name:String,

	/// The numeric phase value.
	Value:u32,

	/// The upstream `<file>:<line>` pointer.
	Origin:String,
}

/// Emit `Generated/Lifecycle.rs` from Rest's lifecyclePhase fact.
///
/// # Errors
///
/// Returns an error when the fact cannot be read or parsed or the generated
/// file cannot be written.
pub(super) fn EmitLifecycle(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {

	Directives.Watch(Facts);

	if !Path::new(Facts).is_file() {
		println!(
			"cargo:warning=lifecycle facts absent ({}); reusing \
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
/// naming a selected symbol that the fact does not carry or a value that does
/// not fit `u8`.
pub(super) fn Fn(At:&Path) -> Result<String, String> {

	let Text = std::fs::read_to_string(At)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let Parsed:Vec<Row> = serde_json::from_str(&Text)
		.map_err(|Each| format!("{}: {Each}", At.display()))?;

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(
		"// Upstream lifecycle phases derived by Maintain Build Mountain from \
		 Rest's",
	);

	Out.Line("// lifecyclePhase fact.");

	for Name in Selected {
		let Row = Find(&Parsed, Name, At)?;

		let Value = u8::try_from(Row.Value).map_err(|_| {
			format!(
				"{}: {Name} value {} does not fit u8",

				At.display(),

				Row.Value
			)
		})?;

		Out.Line(&Hosted::Rust::Blank::Fn());

		Out.Line(&Hosted::Rust::Doc::Fn(&format!(
			"`{Name}` from `{}`.",

			Row.Origin
		)));

		Out.Line(&format!("pub const {Name}:u8 = {Value};"));
	}

	Ok(Out.Finish())
}

/// Find one selected symbol in the parsed fact rows.
fn Find<'a>(
	Parsed:&'a [Row],

	Symbol:&str,

	At:&Path,
) -> Result<&'a Row, String> {

	Parsed.iter().find(|Each| Each.Name == Symbol).ok_or_else(|| {
		format!("{}: {Symbol} is not in the lifecyclePhase fact", At.display())
	})
}
