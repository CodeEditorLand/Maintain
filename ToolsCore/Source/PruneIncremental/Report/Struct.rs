//! # ToolsCore::PruneIncremental::Report::Struct: one Report row
//!
//! ## Contract
//!
//! - `Struct`: the former `Report` struct, docs and pub fields verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `Report` router declares its siblings.

/// The complete result of one `Maintain Clean` run; serialized verbatim by
/// `--JSON`.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	pub Schema: &'static str,

	pub Operation: String,

	pub Mode: String,

	pub TargetDir: String,

	pub Profile: Option<String>,

	pub Keep: usize,

	pub Force: bool,

	pub Refused: bool,

	pub ExitCode: i32,

	pub Message: String,

	pub TotalBytes: Option<u64>,

	pub BudgetBytes: Option<u64>,

	pub ProjectedBytes: Option<u64>,

	pub BudgetMet: Option<bool>,

	pub CandidateCount: usize,

	pub CandidateBytes: u64,

	pub SelectedCount: usize,

	pub SelectedBytes: u64,

	pub Removed: usize,

	pub RemovedBytes: u64,

	pub Failed: usize,

	pub Errors: Vec<String>,

	pub ActiveProcesses: Vec<String>,

	pub Sections: Vec<SectionReport>,
}

use super::super::ActiveProcesses::Fn as ActiveProcesses;
use super::super::SectionReport::Struct as SectionReport;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
