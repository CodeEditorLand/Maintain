//! # Census::By_Crate: count each crate below Element/* and Substrate/*
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Result<Vec<(String, Report::Struct)>, String>`: runs
//!   `Fn::Fn` on each crate directory below workspace `Element/*` and
//!   `Substrate/*`; root Cargo workspace excludes are skipped.
//!
//! ## Limits
//!
//! - Only directories holding a `Cargo.toml` under `Element` or `Substrate` are
//!   reported.

/// Count each crate below `Element/*` and `Substrate/*` under `Root`.
///
/// # Errors
///
/// Returns `Err` when a group or crate directory cannot be read, or when the
/// census of a crate fails.
pub fn Fn(Root:&Path) -> Result<Vec<(String, Struct)>, String> {
	let mut Out:Vec<(String, Struct)> = Vec::new();

	let Excluded =
		crate::Build::Resolution::WorkspaceTopology::Member::Exclude_List(Root);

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

			if Group == "Element"
				&& crate::Build::Resolution::WorkspaceTopology::Member::Excludes_Path(
					Root,
					&Excluded,
					&Path,
				)
			{
				continue;
			}

			if !Path.is_dir() || !Path.join("Cargo.toml").is_file() {
				continue;
			}

			Out.push((
				format!("{Group}/{}", Entry.file_name().to_string_lossy()),
				super::Fn::Fn(&Path)?,
			));
		}
	}

	Out.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Ok(Out)
}

use std::{fs, path::Path};

use super::Report::Struct;
