//! # Performance::Metrics::Sample::Process: build a process-local sample from shared rings and counters
//!
//! ## Contract
//!
//! - `Fn(Selection::Counts::Struct, Fact_Scan) -> Sample::Input::Struct`: build a process-local sample from the stage ring, shared cache and execution counters.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// Build a process-local sample from the stage ring, shared cache and execution
/// counters.
pub fn Fn(
	Selection: Option<Selection>,

	Fact_Scan: Option<Hosted::FactScan::Stats::FactScanStatsRow>,
) -> Sample {
	let Fact_Scan =
		Fact_Scan.or_else(|| Hosted::FactScan::Metrics::Shared().Snapshot());

	Sample {
		Stages: Hosted::Stage::Read(),

		Cache: Some(Hosted::Cache::Metrics::Shared().Snapshot()),

		Cache_Layout: Vec::new(),

		Shards: Some(Hosted::Cache::Metrics::Shards()),

		Fact_Scan,

		Side_Pass: Rest::CLI::Run::Inspect::Fact::SidePassCache::Shared()
			.Snapshot(),

		Scan: Some(Hosted::Scan::Metrics::Snapshot()),

		Documentation: Documentation::Snapshot(),

		Package: Package::Snapshot(),

		Package_Prune: crate::Build::Package::Cache::Last_Prune(),

		Execution: Some(Hosted::Execution::Global::Fn().Metrics()),

		Selection,

		Test: None,

		Outcomes: Vec::new(),

		Verification_Prune: crate::Validate::Incremental::Last_Prune(),

		Parallel_Lanes: None,

		Pipeline: None,

		Shard_Roots: Vec::new(),

		Shard_Root_All: String::new(),

		Certificate: Certificate::Snapshot(),
	}
}

use ::PerformanceDocumentation as Documentation;
use crate::Performance::Metrics::Certificate;
use crate::Performance::Metrics::Package;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Selection::Counts::Struct as Selection;
