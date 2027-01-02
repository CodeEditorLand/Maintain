//! # ToolsCore::PruneIncremental::Resolve_Target: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Resolve_Target` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Resolve `--TargetDir` relative to the Land root.
pub(super) fn Fn(Root: &Path, TargetDir: &Option<PathBuf>) -> PathBuf {
	match TargetDir {
		Some(Path) => {
			if Path.is_absolute() {
				Path.clone()
			} else {
				Root.join(Path)
			}
		},

		None => {
			Root.join(Common::Profile::Layout::Build::TargetDirectory::Const)
		},
	}
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
