//! # ToolsCore::PruneIncremental::Sorted_Unique: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Sorted_Unique` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Sorted, de-duplicated process list for stable messages and JSON.
pub(super) fn Fn(Items: &[String]) -> Vec<String> {
	let mut Unique = Items.to_vec();

	Unique.sort();

	Unique.dedup();

	Unique
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
