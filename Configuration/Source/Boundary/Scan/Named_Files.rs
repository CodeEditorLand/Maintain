//! # Boundary::Scan::Named_Files: collect files named like a forbidden artifact
//!
//! ## Contract
//!
//! - `Fn(Directory, Names, Out)`: collects files under `Directory` whose
//!   path contains one of `Names`, skipping `Target`, `node_modules` and
//!   `.git`.
//!
//! ## Limits
//!
//! - Walks the filesystem; an unreadable directory is skipped.

/// Collects files under `Directory` whose path contains one of `Names`.
pub(in crate::Boundary) fn Fn(
	Directory:&Path,
	Names:&[&str],
	Out:&mut Vec<String>,
) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			let Name =
				Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

			if Name == "Target" || Name == "node_modules" || Name == ".git" {
				continue;
			}

			if Name == "Research" {
				Out.push(Path.display().to_string());

				continue;
			}

			Fn(&Path, Names, Out);

			continue;
		}

		if Names.contains(
			&Path.file_name().and_then(|Each| Each.to_str()).unwrap_or(""),
		) {
			Out.push(Path.display().to_string());
		}
	}
}

use std::path::Path;
