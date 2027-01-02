//! # ToolsCore::PruneIncremental::SectionReport::Kind: canonical Notice kind for one SectionReport row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Notice kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only.

// Canonical prune-section Container kind (`Body = SectionReport`).
Common::Define_Notice_Kind!(
	Kind,
	"PruneSectionReport",
	super::Struct::Struct,
	Columns = [
		"Kind",
		"Profile",
		"Path",
		"CandidateCount",
		"CandidateBytes",
		"SelectedCount",
		"SelectedBytes",
		"Removed",
		"RemovedBytes",
		"Candidates"
	],
	Validate = Validate_Section_Report
);

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
