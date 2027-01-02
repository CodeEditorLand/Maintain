//! # Performance::Metrics::Emit::Verification: build and store the unified metrics report plus the shared verification ledger
//!
//! ## Contract
//!
//! - `Fn(Root, Selection::Counts::Struct, Selection::Test::Struct, Parallel_Lanes) -> Result<Report::Row::Struct, String>`: build and store the unified metrics report from in-process telemetry plus the shared verification ledger.
//! - `With_Bypass(Root, Selection::Counts::Struct, Selection::Test::Struct, Parallel_Lanes, Bypass) -> Result<Report::Row::Struct, String>`: `Fn` with an explicit Full/Release bypass flag for callers without a test selection.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// Build and store the unified metrics report from in-process telemetry plus
/// the shared verification ledger; best effort for stage owners.
pub fn Fn(
	Root: &std::path::Path,

	Selection: Option<Selection>,

	Test: Option<Test_Selection>,

	Parallel_Lanes: Option<usize>,
) -> Result<Report, String> {
	With_Bypass(Root, Selection, Test, Parallel_Lanes, false)
}

/// `Emit::Verification::Fn` with an explicit Full/Release bypass flag for callers
/// that have no `Selection::Test::Struct` to carry the Release flag (CLI Test scenario
/// runs). Bypass clears verification/package prune snapshots from the sample;
/// process-wide `Last_Prune` snapshots are not mutated and the stored Pipeline
/// row is preserved.
pub fn With_Bypass(
	Root: &std::path::Path,

	Selection: Option<Selection>,

	Test: Option<Test_Selection>,

	Parallel_Lanes: Option<usize>,

	Bypass: bool,
) -> Result<Report, String> {
	let mut Sample = Preserve_Pipeline(
		Root,
		Verification_Sample(Root, Selection, Test, Parallel_Lanes),
	);

	Clear_Release_Prune(&mut Sample);

	if Bypass {
		Clear_Bypass_Prune(&mut Sample);
	}

	let Report = Build(&Sample);

	Write_Report(Root, &Report)?;

	Ok(Report)
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Emit::Support::Clear_Bypass_Prune;
use crate::Performance::Metrics::Emit::Support::Clear_Release_Prune;
use crate::Performance::Metrics::Emit::Support::Preserve_Pipeline;
use crate::Performance::Metrics::Report::Row::Struct as Report;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Sample::Verification::Fn as Verification_Sample;
use crate::Performance::Metrics::Selection::Counts::Struct as Selection;
use crate::Performance::Metrics::Selection::Test::Struct as Test_Selection;
use crate::Performance::Metrics::Store::Report::Write as Write_Report;
