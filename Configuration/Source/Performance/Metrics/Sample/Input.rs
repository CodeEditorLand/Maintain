//! # Performance::Metrics::Sample::Input: typed inputs read from existing owners for one metrics report
//!
//! ## Contract
//!
//! - `Struct`: typed inputs read from existing owners for one metrics report (stage records, shared cache, fact scan, side pass, scan, documentation, package, execution, selection, test, outcomes, prune, pipeline, shard roots and certificate collectors).
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// Typed inputs read from existing owners for one metrics report.
#[derive(Clone, Debug, Default)]
pub struct Struct {
	pub Stages: Vec<Hosted::Stage::Record>,

	pub Cache: Option<Hosted::Cache::Metrics::Snapshot>,

	/// Per-family cache layout rows measured from the shared cache root at
	/// `Root`.
	pub Cache_Layout: Vec<Cache_Layout_Row>,

	/// Per-shard fact-cache metrics observed in this process; absent in
	/// explicit test samples so their rows stay empty and deterministic.
	pub Shards: Option<Vec<Hosted::Cache::Metrics::Shard_Snapshot>>,

	pub Fact_Scan: Option<Hosted::FactScan::Stats::FactScanStatsRow>,

	/// Rest Fact side-pass cache metrics from the shared process-local holder.
	pub Side_Pass:
		Option<Rest::CLI::Run::Inspect::Fact::SidePassCache::Summary>,

	pub Scan: Option<Hosted::Scan::Metrics::Snapshot>,

	/// Documentation cache metrics from the shared process-local collector.
	pub Documentation: Option<Documentation::Row>,

	/// Package copy/stage metrics from the shared process-local collector.
	pub Package: Option<Package::Row>,

	/// Last completed package cache prune/invalidation snapshot.
	pub Package_Prune: Option<crate::Build::Package::Cache::Prune_Report>,

	pub Execution: Option<Hosted::Execution::Metrics::Snapshot>,

	pub Selection: Option<Selection>,

	/// Test selection/execution counts from `Test::Impact`.
	pub Test: Option<Test_Selection>,

	/// Shared verification ledger rows from `Validate::Incremental::Outcomes`.
	pub Outcomes: Vec<crate::Validate::Incremental::Outcome_Row>,

	/// Last completed verification-ledger prune/invalidation snapshot.
	pub Verification_Prune: Option<crate::Validate::Incremental::Prune_Report>,

	/// Parallel shard lanes used by the test run, when known.
	pub Parallel_Lanes: Option<usize>,

	/// Shared `Build::Pipeline` DAG/checkpoint outcome projection, when
	/// supplied.
	pub Pipeline: Option<Pipeline_Row>,

	/// Per-shard Store::Shard Merkle roots at `Root`, when known.
	pub Shard_Roots: Vec<(String, String)>,

	/// Whole-store shard Merkle root at `Root`, when known.
	pub Shard_Root_All: String,

	/// Certificate outcome cache collector row from the shared process-local
	/// collector.
	pub Certificate: Option<Certificate::Row>,
}

use ::PerformanceDocumentation as Documentation;
use crate::Performance::Metrics::Cache::Layout::Struct as Cache_Layout_Row;
use crate::Performance::Metrics::Certificate;
use crate::Performance::Metrics::Package;
use crate::Performance::Metrics::Pipeline::Row::Struct as Pipeline_Row;
use crate::Performance::Metrics::Selection::Counts::Struct as Selection;
use crate::Performance::Metrics::Selection::Test::Struct as Test_Selection;
