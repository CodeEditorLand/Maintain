//! # Census: counts over the Land Rust tree
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Result<Report, String>`: walk `Root` and count Rust
//!   files, lines, tests, panic-prone tokens, raw capability attributes and
//!   Element assembly declarations.
//! - `By_Crate(Root:&Path) -> Result<Vec<(String, Report)>, String>`: run `Fn`
//!   on each crate directory below `Element/*` and `Substrate/*`.
//! - `MUST` skip `Target`, `node_modules` and `.git` directories (mechanism:
//!   `matches!` guard in the walk).
//! - Refuses a missing root or an unreadable directory (mechanism: `Guard` and
//!   `Result` from `fs::read_dir`).
//! - Skips an unreadable entry or file rather than counting it as empty
//!   (mechanism: `Take_Ok_Or(..., continue)`).
//!
//! ## Limits
//!
//! - Does not parse Rust: every count is a textual match, so tokens inside
//!   comments and strings are counted too.
//! - Does not follow a fixed crate list; only directories holding a
//!   `Cargo.toml` under `Element` or `Substrate` are reported.
//! - Does not write anything.
//!
//! Because: centralisation claims are numbers, and one function produces the
//! before-and-after counts reproducibly.

use std::{fs, path::Path};

/// The counts for one tree walk.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {

	/// Number of `.rs` files read.
	pub Files:usize,

	/// Total lines across those files.
	pub Lines:usize,

	/// Number of `#[test]` markers.
	pub Tests:usize,

	/// Number of `.unwrap(` call sites.
	pub Unwraps:usize,

	/// Number of `.expect(` call sites.
	pub Expects:usize,

	/// Number of `panic!(` call sites.
	pub Panics:usize,

	/// Number of `unreachable!(` call sites.
	pub Unreachables:usize,

	/// Number of `todo!(` call sites.
	pub Todos:usize,

	/// Number of `unimplemented!(` call sites.
	pub Unimplementeds:usize,

	/// Number of raw `#[cfg(...land_cap...)]` attribute lines.
	pub Raw_Cfg:usize,

	/// Lines in `Configuration/Build.rs` scripts and their `Build/` modules.
	pub Build_Script_Lines:usize,

	/// Number of `Element_Assembly!` macro declarations.
	pub Element_Assemblies:usize,

	/// Number of material tuples inside Element assembly declarations.
	pub Materials:usize,
}

/// Count each crate below `Element/*` and `Substrate/*` under `Root`.
///
/// # Errors
///
/// Returns `Err` when a group or crate directory cannot be read, or when the
/// census of a crate fails.
pub fn By_Crate(Root:&Path) -> Result<Vec<(String, Report)>, String> {

	let mut Out:Vec<(String, Report)> = Vec::new();

	for Group in ["Element", "Substrate"] {
		let Directory = Root.join(Group);

		if !Directory.is_dir() {
			continue;
		}

		let Entries = fs::read_dir(&Directory).map_err(|Why| {
			format!("cannot read `{}`: {Why}", Directory.display())
		})?;

		for Entry in Entries {
			let Entry = M!(Take_Ok_Or(Entry, Entry, _, continue));

			let Path = Entry.path();

			if !Path.is_dir() || !Path.join("Cargo.toml").is_file() {
				continue;
			}

			Out.push((
				format!("{Group}/{}", Entry.file_name().to_string_lossy()),

				Fn(&Path)?,
			));
		}
	}

	Out.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Ok(Out)
}

/// Count the Rust tree below `Root`.
///
/// # Errors
///
/// Returns `Err` when `Root` does not exist or a directory below it cannot
/// be read.
pub fn Fn(Root:&Path) -> Result<Report, String> {

	M!(Guard(
		Root.exists(),

		format!("census root `{}` does not exist", Root.display())
	));

	let mut Out = Report::default();

	Walk(Root, &mut Out)?;

	Ok(Out)
}

/// Accumulate the counts for one directory tree into `Out`.
fn Walk(Directory:&Path, Out:&mut Report) -> Result<(), String> {

	let Entries = fs::read_dir(Directory).map_err(|Why| {
		format!("cannot read `{}`: {Why}", Directory.display())
	})?;

	for Entry in Entries {
		let Entry = M!(Take_Ok_Or(Entry, Entry, _, continue));

		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if Path.is_dir() {
			if crate::Runtime::Walk::Skip::Build(Name.as_ref()) {
				continue;
			}

			Walk(&Path, Out)?;

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Text = M!(Take_Ok_Or(fs::read_to_string(&Path), Text, _, continue));

		Out.Files += 1;

		Out.Lines += Text.lines().count();

		// Slash-normalise before matching the repository layout: a native
		// Windows path uses `\` and would miss both build-script rules.
		let Where = Spatial::Path::Slash(&Path.to_string_lossy());

		if Where.ends_with("/Configuration/Build.rs")

			|| Where.contains("/Configuration/Build/")

		{
			Out.Build_Script_Lines += Text.lines().count();
		}

		let Capability = concat!("land_", "cap_");

		for Line in Text.lines() {
			let Trimmed = Line.trim();

			if Trimmed.starts_with("#[cfg(") && Trimmed.contains(Capability) {
				Out.Raw_Cfg += 1;
			}
		}

		if Text.contains("Element_Assembly!") {
			Out.Element_Assemblies += Text.matches("Element_Assembly!").count();

			for Line in Text.lines() {
				if Line.trim_start().starts_with("(\"") {
					Out.Materials += 1;
				}
			}
		}

		Out.Tests += Text.matches("#[test]").count();

		Out.Unwraps += Text.matches(".unwrap(").count();

		Out.Expects += Text.matches(".expect(").count();

		Out.Panics += Text.matches("panic!(").count();

		Out.Unreachables += Text.matches("unreachable!(").count();

		Out.Todos += Text.matches("todo!(").count();

		Out.Unimplementeds += Text.matches("unimplemented!(").count();
	}

	Ok(())
}
