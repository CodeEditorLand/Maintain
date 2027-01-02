//! # Performance::Metrics::Emit::Pipeline: build and store the unified metrics report plus one pipeline projection
//!
//! ## Contract
//!
//! - `Fn(Root, Pipeline) -> Result<Report::Row::Struct, String>`: build and store the unified metrics report from in-process telemetry plus one shared `Build::Pipeline::Report` projection.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// Build and store the unified metrics report from in-process telemetry plus
/// one shared `Build::Pipeline::Report` projection; best effort for stage
/// owners (an emit failure never fails or alters the pipeline report). A
/// bypass pipeline report (`Pipeline.Bypass`) clears verification/package
/// prune snapshots in both the top-level report and `Pipeline::Row::Struct`, so a
/// caller-supplied prune can never project as a bypass run's outcome.
pub fn Fn(
	Root: &std::path::Path,

	Pipeline: &crate::Build::Pipeline::Report,
) -> Result<Report, String> {
	let mut Sample = Bind_Shard_Provenance(
		Root,
		Bind_Cache_Layout(Root, Process_Sample(None, None)),
	);

	Sample.Outcomes = crate::Validate::Incremental::Outcomes(Root);

	// The pipeline report owns this run's prune/impact context: use it rather
	// than a previous process-wide Last_Prune snapshot so full/release bypass
	// and deferred-maintenance runs report no prune for this run consistently
	// in both the top-level metrics row and Pipeline::Row::Struct.
	let mut Row = Pipeline_Row::From_Report(Pipeline);

	if Pipeline.Bypass {
		// Bypass (Full/Release/forced) runs never prune: clear any
		// caller-supplied prune snapshot in both projections so a bypass report
		// can never present a stale or foreign prune as this run's outcome.
		Sample.Verification_Prune = None;

		Sample.Package_Prune = None;

		Row.Verification_Prune = None;
	} else {
		Sample.Verification_Prune = Pipeline.Verification_Prune.clone();
	}

	Sample.Pipeline = Some(Row);

	let Report = Build(&Sample);

	Write_Report(Root, &Report)?;

	Ok(Report)
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Pipeline::Row::Struct as Pipeline_Row;
use crate::Performance::Metrics::Report::Row::Struct as Report;
use crate::Performance::Metrics::Sample::Bind::Cache_Layout as Bind_Cache_Layout;
use crate::Performance::Metrics::Sample::Bind::Shard_Provenance as Bind_Shard_Provenance;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Sample::Process::Fn as Process_Sample;
use crate::Performance::Metrics::Store::Report::Write as Write_Report;
