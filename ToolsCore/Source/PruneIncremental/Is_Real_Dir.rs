//! # ToolsCore::PruneIncremental::Is_Real_Dir: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Is_Real_Dir` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// True when `Path` is a real directory (not a symlink/reparse point).
pub(super) fn Fn(Path: &Path) -> bool {
	std::fs::symlink_metadata(Path)
		.map(|Each| Each.file_type().is_dir() && !Each.file_type().is_symlink())
		.unwrap_or(false)
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
