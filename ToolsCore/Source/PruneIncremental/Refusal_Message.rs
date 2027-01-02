//! # ToolsCore::PruneIncremental::Refusal_Message: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Refusal_Message` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Refusal message shared by the initial guard and the pre-delete re-check.
pub(super) fn Fn(Active: &[String]) -> String {
	format!(
		"Refusing to clean while build processes are running ({}). Wait for the build to finish, or pass --Force if you are sure.",
		Active.join(", ")
	)
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
