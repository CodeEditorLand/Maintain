//! # ToolsCore::PruneIncremental::Mtime_Ms: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Mtime_Ms` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Modification time in milliseconds since the Unix epoch (0 when unknown).
pub(super) fn Fn(Path: &Path) -> u64 {
	std::fs::symlink_metadata(Path)
		.and_then(|Each| Each.modified())
		.ok()
		.map(Hosted::Time::Unix_Millis::Fn)
		.unwrap_or(0)
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
