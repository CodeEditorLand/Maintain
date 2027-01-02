//! # ToolsCore::PruneIncremental::Summarize: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Summarize` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Final summary line for the report message.
pub(super) fn Fn(Report: &Report, Options: &Options) -> String {
	let Mode = match Options.Apply {
		true => "PRUNE",

		false => "DRY-RUN",
	};

	let Unit = match Options.Scope {
		Scope::Incremental => "session(s)",

		_ => "item(s)",
	};

	let mut Line = match Options.Apply {
		true => {
			format!(
				"{Mode}: removed {} {Unit}, {:.1} MiB across {}",
				Report.Removed,
				MiB(Report.RemovedBytes),
				Scope_Summary(Report, Options)
			)
		},

		false => {
			format!(
				"{Mode}: {:.1} MiB reclaimable across {}; pass --Apply to delete",
				MiB(Report.SelectedBytes),
				Scope_Summary(Report, Options)
			)
		},
	};

	if let Some(Budget) = Report.BudgetBytes {
		if let Some(Projected) = Report.ProjectedBytes {
			let Met = Report.BudgetMet.unwrap_or(false);

			let _ = write!(
				Line,
				"; budget {:.1} MiB, projected {:.1} MiB ({})",
				MiB(Budget),
				MiB(Projected),
				if Met { "budget met" } else { "budget not met" }
			);

			if !Met {
				Line.push_str(": lower --Keep or clean other target variants");
			}
		}
	}

	if Report.Failed > 0 {
		let _ = write!(Line, "; {} failed", Report.Failed);
	}

	Line
}


use super::MiB::Fn as MiB;
use super::Scope_Summary::Fn as Scope_Summary;
use super::Options::Struct as Options;
use super::Report::Struct as Report;
use super::Scope::Enum as Scope;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
