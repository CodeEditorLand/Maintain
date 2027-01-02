//! # ToolsCore::PruneIncremental::Session: internal incremental-scan session state
//!
//! ## Contract
//!
//! - `Struct`: the former private `Session` struct with `pub(super)` fields.
//!
//! ## Limits
//!
//! - Internal scan state only.

/// Internal incremental-scan state for one discovered session directory
/// (full path, name, mtime, mode). Not a domain row or Container body.
pub(super) struct Struct {
	pub(super) Full: PathBuf,

	pub(super) Name: String,

	pub(super) Mtime: u64,

	pub(super) ModeName: String,
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
