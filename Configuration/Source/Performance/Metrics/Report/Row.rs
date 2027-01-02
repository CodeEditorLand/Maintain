//! # Performance::Metrics::Report::Row: the unified land.performance.metrics/1 report
//!
//! ## Contract
//!
//! - `Struct`: the unified `land.performance.metrics/1` report over stage, cache, fact-scan, selection, verification, pipeline, execution and fan-out rows.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// The unified `land.performance.metrics/1` report.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Report schema tag (`Report::Schema::Const`).
	pub Schema: String,

	/// Per-`(Stage, Owner)` rows sorted by stage then owner.
	pub Stages: Vec<Stage_Row>,

	/// Shared cache and compaction counter snapshot, when observed in this
	/// process.
	pub Cache: Option<Cache_Row>,

	/// Per-family shared cache layout, size accounting and last collection
	/// rows.
	#[serde(default)]
	pub Cache_Layout: Vec<Cache_Layout_Row>,

	/// Fact scan statistics, when supplied by the scan owner.
	pub Fact_Scan: Option<Fact_Row>,

	/// Rest Fact side-pass cache summary, when recorded in this process.
	#[serde(default)]
	pub Side_Pass: Option<Side_Pass::Row>,

	/// Shared scanner cache counters, when observed in this process.
	pub Scan: Option<Scan_Row>,

	/// Documentation cache hit/miss/why and reused pages/cards, when observed.
	pub Documentation: Option<Documentation::Row>,

	/// Package copy/stage cache, reuse, copy and wall metrics, when observed.
	#[serde(default)]
	pub Package: Option<Package::Row>,

	/// Last completed package cache prune/invalidation snapshot, when
	/// observed.
	#[serde(default)]
	pub Package_Prune: Option<crate::Build::Package::Cache::Prune_Report>,

	/// Gate/Validate selection and outcome reuse, when supplied.
	pub Selection: Option<Selection_Row>,

	/// Test and verification outcome metrics, when supplied or observed.
	pub Verification: Option<Verification_Row>,

	/// Last completed verification-ledger prune/invalidation snapshot, when
	/// observed.
	#[serde(default)]
	pub Verification_Prune: Option<crate::Validate::Incremental::Prune_Report>,

	/// Shared `Build::Pipeline` DAG/checkpoint outcome projection, when a
	/// pipeline run was supplied.
	#[serde(default)]
	pub Pipeline: Option<Pipeline_Row>,

	/// Execution lane snapshot, when observed in this process.
	pub Execution: Option<Execution_Row>,

	/// Build fan-out summary (always present; zero without stage records).
	pub Fanout: Fanout_Row,
}

use ::PerformanceDocumentation as Documentation;
use crate::Performance::Metrics::Cache::Layout::Struct as Cache_Layout_Row;
use crate::Performance::Metrics::Cache::Row::Struct as Cache_Row;
use crate::Performance::Metrics::Execution::Row::Struct as Execution_Row;
use crate::Performance::Metrics::Fact::Struct as Fact_Row;
use crate::Performance::Metrics::Package;
use crate::Performance::Metrics::Pipeline::Row::Struct as Pipeline_Row;
use crate::Performance::Metrics::Report::Fanout::Struct as Fanout_Row;
use crate::Performance::Metrics::Scan::Struct as Scan_Row;
use crate::Performance::Metrics::Selection::Row::Struct as Selection_Row;
use crate::Performance::Metrics::Side_Pass;
use crate::Performance::Metrics::Stage::Row::Struct as Stage_Row;
use crate::Performance::Metrics::Verification::Row::Struct as Verification_Row;
