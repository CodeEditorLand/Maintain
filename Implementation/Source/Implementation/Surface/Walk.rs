//! # Implementation::Surface::Walk: Walk one directory tree collecting `.rs` surface files.
//!
//! ## Contract
//!
//! - `Fn`: Walk one directory tree collecting `.rs` surface files through the
//!   shared `Hosted::Scan::Files` walker (links followed, unreadable entries
//!   refused), as `<Family>/<relative-stem>`.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Surface`; the parent module owns the shared
//!   contract.

/// Walk one directory tree collecting `.rs` surface files.
pub fn Fn(
	Base: &Path,

	At: &Path,

	Family: &str,

	Out: &mut Vec<String>,
) -> Result<(), String> {
	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &["rs"],

		Suffixes: &[],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: true,
	};

	let Files = Hosted::Scan::Files::Try(At, &Options).map_err(|Why| {
		format!("implementation: cannot read `{}`: {Why}", At.display())
	})?;

	for Path in Files {
		let Relative = M!((Path
			.strip_prefix(Base)) |> Context("implementation"))?;

		let Mut = Hosted::Path::Slash::Fn(&Relative.to_string_lossy());

		let Stem = Mut.strip_suffix(".rs").unwrap_or(Mut.as_str());

		Out.push(format!("{Family}/{Stem}"));
	}

	Ok(())
}

use std::path::Path;
