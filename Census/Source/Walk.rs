//! # Census::Walk: accumulate counts for one directory tree
//!
//! ## Contract
//!
//! - `Fn(Directory, Out)`: accumulates the counts for one directory tree into
//!   `Out`.
//! - `MUST` skip `Target`, `node_modules` and `.git` directories (mechanism:
//!   `Runtime::Walk::Skip::Build::Fn`).
//! - Skips an unreadable entry or file rather than counting it as empty
//!   (mechanism: `Take_Ok_Or(..., continue)`).
//!
//! ## Limits
//!
//! - Does not parse Rust: every count is a textual match, so tokens inside
//!   comments and strings are counted too.

/// Accumulate the counts for one directory tree into `Out`.
pub(crate) fn Fn(
	Directory: &Path,

	Out: &mut CensusReportRow,
) -> Result<(), String> {
	let Entries = fs::read_dir(Directory).map_err(|Why| {
		format!("cannot read `{}`: {Why}", Directory.display())
	})?;

	for Entry in Entries {
		let Entry = M!(Take_Ok_Or(Entry, Entry, _, continue));

		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if Path.is_dir() {
			if ::Runtime::Walk::Skip::Build::Fn(Name.as_ref()) {
				continue;
			}

			Fn(&Path, Out)?;

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Text =
			M!(Take_Ok_Or(Hosted::Scan::File::Text(&Path), Text, _, continue));

		Out.Files += 1;

		Out.Lines += Text.lines().count();

		// Slash-normalise before matching the repository layout: a native
		// Windows path uses `\` and would miss both build-script rules.
		let Where = Spatial::Path::Slash::Fn(&Path.to_string_lossy());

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

use std::{fs, path::Path};

use super::Report::CensusReportRow;
