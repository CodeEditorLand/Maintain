//! # ToolsCore::PruneIncremental::Validate_Profile: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Validate_Profile` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// A profile filter must be one plain directory name directly under the target
/// directory.
pub(super) fn Fn(Profile: &str) -> Result<(), String> {
	if Profile.is_empty() || Profile == "." || Profile == ".." {
		return Err(format!(
			"invalid --Profile '{Profile}': expected one target profile directory name"
		));
	}

	if Profile == Trash_Directory {
		return Err(format!(
			"invalid --Profile '{Profile}': reserved cleanup directory"
		));
	}

	if Profile.chars().any(|Each| {
		Each == '/' || Each == '\\' || Each == ':' || Each.is_control()
	}) {
		return Err(format!(
			"invalid --Profile '{Profile}': must not contain path separators or control characters"
		));
	}

	Ok(())
}


use super::Trash_Directory::Const as Trash_Directory;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
