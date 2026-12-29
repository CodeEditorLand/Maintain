//! # Console::Condense::Snapshot: Digest every `Model/*.md` file that can exist before the run.
//!
//! ## Contract
//!
//! - `Fn`: Digest every `Model/*.md` file that can exist before the run.
//!
//! ## Limits
//!
//! - One leaf of `Console::Condense`; the parent module owns the shared
//!   contract.

/// Digest every `Model/*.md` file that can exist before the run.
pub(in crate::Console) fn Fn(
	Dir:&Path,

	Element:&str,

	Root:&Path,
) -> BBTreeMap<PathBuf, String> {
	let mut Out:BBTreeMap<PathBuf, String> = BBTreeMap::new();

	match Element {
		"all" | "All" => {
			for Each in
				crate::Build::Resolution::WorkspaceTopology::Member::Element_Directories(
					Root,
				)
			{
				crate::Console::Condense::Snapshot_Dir::Fn(
					&Each.join("Model"),
					&mut Out,
				);
			}

			crate::Console::Condense::Snapshot_Dir::Fn(
				&Root.join("Substrate").join("Store").join("Model"),
				&mut Out,
			);
		},

		_ => {
			crate::Console::Condense::Snapshot_Dir::Fn(
				&Dir.join("Model"),
				&mut Out,
			);
		},
	}

	Out
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
