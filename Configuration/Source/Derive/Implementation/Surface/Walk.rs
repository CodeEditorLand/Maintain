//! # Derive::Implementation::Surface::Walk: Walk one directory tree collecting `.rs` surface files.
//!
//! ## Contract
//!
//! - `Fn`: Walk one directory tree collecting `.rs` surface files.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Surface`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Walk one directory tree collecting `.rs` surface files.
pub(crate) fn Fn(
	Base:&Path,

	At:&Path,

	Family:&str,

	Out:&mut Vec<String>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(At).map_err(|Why| {
		format!("implementation: cannot read `{}`: {Why}", At.display())
	})?;

	let mut Paths:Vec<PathBuf> =
		Entries.flatten().map(|Each| Each.path()).collect();

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Fn(Base, &Path, Family, Out)?;

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Relative = Path
			.strip_prefix(Base)
			.map_err(|Why| format!("implementation: {}", Why))?;

		let Mut = Relative.to_string_lossy().replace('\\', "/");

		let Stem = Mut.strip_suffix(".rs").unwrap_or(Mut.as_str());

		Out.push(format!("{Family}/{Stem}"));
	}

	Ok(())
}
