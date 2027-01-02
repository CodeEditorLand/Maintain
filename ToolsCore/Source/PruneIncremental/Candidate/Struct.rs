//! # ToolsCore::PruneIncremental::Candidate::Struct: one Candidate row
//!
//! ## Contract
//!
//! - `Struct`: the former `Candidate` struct, docs and pub fields verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `Candidate` router declares its siblings.

/// One cleanup candidate; `Full` and `Parent` are internal path guards and are
/// not serialized.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	pub Kind: String,

	pub Profile: Option<String>,

	pub Crate: Option<String>,

	pub Mode: Option<String>,

	pub Name: String,

	pub Bytes: u64,

	pub MtimeMs: u64,

	pub Path: String,

	pub Selected: bool,

	pub Removed: bool,

	#[serde(skip)]
	pub Parent: PathBuf,

	#[serde(skip)]
	pub Full: PathBuf,

	#[serde(skip)]
	pub IsDirectory: bool,
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
