//! # DeriveReverse::Reverse::Sender::Scan::Walk: Collect every `.rs` file under `Dir`, sorted per directory.
//!
//! ## Contract
//!
//! - `Fn`: Collect every `.rs` file under `Dir`, sorted per directory.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Scan`; the parent module owns
//!   the shared contract.

/// Collect every `.rs` file under `Dir`, sorted per directory.
pub fn Fn(Dir: &Path, Out: &mut Vec<PathBuf>) {
	let Entries = match std::fs::read_dir(Dir) {
		Ok(Each) => Each,

		Err(_) => return,
	};

	let mut Paths: Vec<PathBuf> =
		Entries.filter_map(|Each| Each.ok()).map(|Each| Each.path()).collect();

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Fn(&Path, Out);
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("rs")
		{
			Out.push(Path);
		}
	}
}

use std::path::{Path, PathBuf};
