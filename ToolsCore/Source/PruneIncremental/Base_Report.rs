//! # ToolsCore::PruneIncremental::Base_Report: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Base_Report` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Build the base report before scanning.
pub(super) fn Fn(Options: &Options, TargetDir: &Path, Keep: usize) -> Report {
	Report {
		Schema: Schema_Tag,

		Operation: Options.Scope.Label().to_string(),

		Mode: match Options.Apply {
			true => "Apply".to_string(),

			false => "DryRun".to_string(),
		},

		TargetDir: TargetDir.to_string_lossy().to_string(),

		Profile: Options.Profile.clone(),

		Keep,

		Force: Options.Force,

		Refused: false,

		ExitCode: 0,

		Message: String::new(),

		TotalBytes: None,

		BudgetBytes: Options.Budget,

		ProjectedBytes: None,

		BudgetMet: None,

		CandidateCount: 0,

		CandidateBytes: 0,

		SelectedCount: 0,

		SelectedBytes: 0,

		Removed: 0,

		RemovedBytes: 0,

		Failed: 0,

		Errors: Vec::new(),

		ActiveProcesses: Vec::new(),

		Sections: Vec::new(),
	}
}


use super::ActiveProcesses::Fn as ActiveProcesses;
use super::Schema_Tag::Const as Schema_Tag;
use super::Options::Struct as Options;
use super::Report::Struct as Report;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
