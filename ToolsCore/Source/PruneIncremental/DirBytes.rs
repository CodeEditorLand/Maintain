//! # ToolsCore::PruneIncremental::DirBytes: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::DirBytes` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Recursively sum file sizes below `Path`, skipping symlinks and vanished
/// entries.
pub(super) fn Fn(Path: &Path) -> u64 {
	let mut Total = 0u64;

	let mut Stack: Vec<PathBuf> = vec![Path.to_path_buf()];

	while let Some(Current) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&Current) else {
			continue;
		};

		for Entry in Entries.filter_map(Result::ok) {
			let Ok(FileType) = Entry.file_type() else {
				continue;
			};

			if FileType.is_symlink() {
				continue;
			}

			let Full = Entry.path();

			if FileType.is_dir() {
				Stack.push(Full);
			} else if let Ok(Metadata) = Entry.metadata() {
				Total = Total.saturating_add(Metadata.len());
			}
		}
	}

	Total
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
