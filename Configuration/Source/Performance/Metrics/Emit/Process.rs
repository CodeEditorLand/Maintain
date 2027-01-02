//! # Performance::Metrics::Emit::Process: build and store the unified metrics report from in-process telemetry
//!
//! ## Contract
//!
//! - `Fn(Root, Selection::Counts::Struct, Fact_Scan) -> Result<Report::Row::Struct, String>`: build and store the unified metrics report from in-process telemetry.
//! - `With_Bypass(Root, Selection::Counts::Struct, Fact_Scan, Bypass) -> Result<Report::Row::Struct, String>`: `Fn` with an explicit Full/Release bypass flag that clears verification and package prune snapshots.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// Build and store the unified metrics report from in-process telemetry.
///
/// Best effort for stage owners: the caller ignores the error so metrics never
/// fail a build, gate or regeneration.
pub fn Fn(
	Root: &std::path::Path,

	Selection: Option<Selection>,

	Fact_Scan: Option<Hosted::FactScan::Stats::FactScanStatsRow>,
) -> Result<Report, String> {
	With_Bypass(Root, Selection, Fact_Scan, false)
}

/// `Emit::Process::Fn` with an explicit Full/Release bypass flag: when `Bypass` is
/// true, verification and package prune snapshots are cleared from the sample
/// instead of projecting stale process-wide `Last_Prune` values (no prune ran).
pub fn With_Bypass(
	Root: &std::path::Path,

	Selection: Option<Selection>,

	Fact_Scan: Option<Hosted::FactScan::Stats::FactScanStatsRow>,

	Bypass: bool,
) -> Result<Report, String> {
	let mut Sample =
		Preserve_Pipeline(Root, Process_Sample(Selection, Fact_Scan));

	Sample = Bind_Cache_Layout(Root, Sample);

	Sample = Bind_Shard_Provenance(Root, Sample);

	Sample.Outcomes = crate::Validate::Incremental::Outcomes(Root);

	if Bypass {
		Clear_Bypass_Prune(&mut Sample);
	}

	let Report = Build(&Sample);

	Write_Report(Root, &Report)?;

	Ok(Report)
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Emit::Support::Clear_Bypass_Prune;
use crate::Performance::Metrics::Emit::Support::Preserve_Pipeline;
use crate::Performance::Metrics::Report::Row::Struct as Report;
use crate::Performance::Metrics::Sample::Bind::Cache_Layout as Bind_Cache_Layout;
use crate::Performance::Metrics::Sample::Bind::Shard_Provenance as Bind_Shard_Provenance;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Sample::Process::Fn as Process_Sample;
use crate::Performance::Metrics::Selection::Counts::Struct as Selection;
use crate::Performance::Metrics::Store::Report::Write as Write_Report;
