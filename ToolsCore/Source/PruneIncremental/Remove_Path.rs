//! # ToolsCore::PruneIncremental::Remove_Path: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Remove_Path` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Remove one already-staged tombstone (directory or file; never follows a
/// symlink).
pub(super) fn Fn(Path: &Path) -> std::io::Result<()> {
	let Metadata = std::fs::symlink_metadata(Path)?;

	if Metadata.file_type().is_dir() && !Metadata.file_type().is_symlink() {
		std::fs::remove_dir_all(Path)
	} else {
		std::fs::remove_file(Path)
	}
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
