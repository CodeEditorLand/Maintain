//! # ToolsCore::PruneIncremental::SectionReport::Struct: one SectionReport row
//!
//! ## Contract
//!
//! - `Struct`: the former `SectionReport` struct, docs and pub fields verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `SectionReport` router declares its siblings.

/// One scanned scope (one target profile's `incremental`, `tmp` or
/// `build-reactor`).
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	pub Kind: String,

	pub Profile: Option<String>,

	pub Path: String,

	pub CandidateCount: usize,

	pub CandidateBytes: u64,

	pub SelectedCount: usize,

	pub SelectedBytes: u64,

	pub Removed: usize,

	pub RemovedBytes: u64,

	pub Candidates: Vec<Candidate>,
}

use super::super::Candidate::Struct as Candidate;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
