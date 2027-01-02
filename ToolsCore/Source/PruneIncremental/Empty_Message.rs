//! # ToolsCore::PruneIncremental::Empty_Message: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Empty_Message` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// No-candidate message for the selected scope.
pub(super) fn Fn(
	Options: &Options,

	TargetDir: &Path,

	Keep: usize,

	BudgetMet: Option<bool>,
) -> String {
	let mut Message = match Options.Scope {
		Scope::Incremental => {
			format!(
				"No stale incremental sessions under {} (keep newest {Keep} per crate)",
				TargetDir.display()
			)
		},

		Scope::Temp => {
			format!(
				"No target temp entries under {}",
				TargetDir.join("tmp").display()
			)
		},

		Scope::Cache => {
			format!(
				"No rebuildable cache under {}",
				TargetDir.join("build-reactor").display()
			)
		},

		Scope::All => {
			format!(
				"No stale incremental sessions, temp entries or rebuildable caches under {}",
				TargetDir.display()
			)
		},
	};

	if BudgetMet == Some(false) {
		Message.push_str("; budget not met");

		if let Some(Budget) = Options.Budget {
			let _ = write!(Message, " (budget {:.1} MiB)", MiB(Budget));
		}
	}

	Message
}


use super::MiB::Fn as MiB;
use super::Options::Struct as Options;
use super::Scope::Enum as Scope;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
