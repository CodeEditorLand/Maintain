//! # Console::Condense::Snapshot_Dir: Digest every Markdown file in one Model directory.
//!
//! ## Contract
//!
//! - `Fn`: Digest every Markdown file in one Model directory.
//!
//! ## Limits
//!
//! - One leaf of `Console::Condense`; the parent module owns the shared
//!   contract.

/// Digest every Markdown file in one Model directory.
pub(in crate::Console) fn Fn(Model:&Path, Out:&mut BBTreeMap<PathBuf, String>) {

	let Ok(Entries) = std::fs::read_dir(Model) else {
		return;
	};

	for Each in Entries.flatten() {
		let At = Each.path();

		if (At).extension().and_then(|Each| Each.to_str()) != Some("md") {
			continue;
		}

		match std::fs::read_to_string(&At) {
			Ok(Text) => {
				Out.insert(
					At.canonicalize().unwrap_or_else(|_| At.clone()),

					Projective::File::Digest_Of::Fn(&Text),
				);
			},

			Err(_) => {},
		}
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
