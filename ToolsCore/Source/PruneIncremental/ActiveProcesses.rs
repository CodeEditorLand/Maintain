//! # ToolsCore::PruneIncremental::ActiveProcesses: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::ActiveProcesses` signature and body verbatim (cfg-exclusive platform copies); sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Names of running build processes this cleanup must not race. The current
/// process is excluded so a Maintain invocation does not refuse on itself.
#[cfg(windows)]
pub(super) fn Fn() -> Vec<String> {
	let Specification = Hosted::Process::Specification::Specification::New("tasklist")
		.With_Arguments(["/FO", "CSV", "/NH"])
		.With_OutputLimit(usize::MAX);

	let Ok(Outcome) = Hosted::Process::Run::Block(
		&Specification,
		&Hosted::Process::Cancellation::New(),
	) else {
		return Vec::new();
	};

	let Text = Outcome.Stdout.Text();

	Parse_Windows_Tasklist(&Text, std::process::id())
}

/// Names of running build processes this cleanup must not race.
#[cfg(not(windows))]
pub(super) fn Fn() -> Vec<String> {
	let OwnPID = std::process::id();

	let Specification = Hosted::Process::Specification::Specification::New("ps")
		.With_Arguments(["-A", "-o", "pid=,comm="])
		.With_OutputLimit(usize::MAX);

	let Ok(Outcome) = Hosted::Process::Run::Block(
		&Specification,
		&Hosted::Process::Cancellation::New(),
	) else {
		return Vec::new();
	};

	let Text = Outcome.Stdout.Text();

	Parse_Ps(&Text, OwnPID)
}


use super::Parse_Windows_Tasklist::Fn as Parse_Windows_Tasklist;
use super::Parse_Ps::Fn as Parse_Ps;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
