//! # ToolsCore::PruneIncremental::Render_JSON: one public prune leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Render_JSON` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Serialize one report as deterministic pretty JSON with a trailing newline
/// (the `println!` in `Execute` adds the newline).
pub fn Fn(Report: &Report) -> Result<String, serde_json::Error> {
	serde_json::to_string_pretty(Report)
}


use super::Report::Struct as Report;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
