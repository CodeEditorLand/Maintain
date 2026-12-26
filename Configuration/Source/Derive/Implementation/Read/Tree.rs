//! # Derive::Implementation::Read::Tree: Read one repository-relative module file plus every non-test `.rs` file under its companion directory.
//!
//! ## Contract
//!
//! - `Fn`: Read the module file and, when `<module>/` exists beside it, every
//!   non-test `.rs` file below that directory in sorted path order.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Read`; the parent module owns the
//!   shared contract.

/// Read the module file and every non-test `.rs` file under its companion
/// directory.
pub(crate) fn Fn(LandRoot:&Path, Relative:&str) -> Result<String, String> {
	let mut Text = Read(LandRoot, Relative)?;

	let Stem = Relative.strip_suffix(".rs").unwrap_or(Relative);

	let Directory = LandRoot.join(Stem);

	if Directory.is_dir() {
		Collect(&Directory, &mut Text)?;
	}

	Ok(Text)
}

/// Append every non-test `.rs` file below one directory in sorted path order.
fn Collect(At:&Path, Text:&mut String) -> Result<(), String> {
	let Entries = std::fs::read_dir(At).map_err(|Why| {
		format!("implementation: cannot read `{}`: {Why}", At.display())
	})?;

	let mut Paths:Vec<PathBuf> =
		Entries.flatten().map(|Each| Each.path()).collect();

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Collect(&Path, Text)?;

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		if Path.file_name().and_then(|Each| Each.to_str()) == Some("Test.rs") {
			continue;
		}

		let Part = std::fs::read_to_string(&Path).map_err(|Why| {
			format!("implementation: cannot read `{}`: {Why}", Path.display())
		})?;

		Text.push('\n');

		Text.push_str(&Part);
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use crate::Derive::Implementation::Read::Read::Fn as Read;
