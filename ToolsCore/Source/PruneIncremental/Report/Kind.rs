//! # ToolsCore::PruneIncremental::Report::Kind: canonical Notice kind for one Report row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Notice kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only.

// Canonical prune-report Container kind (`Body = Report`).
Common::Define_Notice_Kind!(
	Kind,
	"PruneReport",
	super::Struct::Struct,
	Columns = [
		"Schema",
		"Operation",
		"Mode",
		"TargetDir",
		"Profile",
		"Keep",
		"Force",
		"Refused",
		"ExitCode",
		"Message",
		"TotalBytes",
		"BudgetBytes",
		"ProjectedBytes",
		"BudgetMet",
		"CandidateCount",
		"CandidateBytes",
		"SelectedCount",
		"SelectedBytes",
		"Removed",
		"RemovedBytes",
		"Failed",
		"Errors",
		"ActiveProcesses",
		"Sections"
	],
	Validate = super::Validate::Fn
);

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
