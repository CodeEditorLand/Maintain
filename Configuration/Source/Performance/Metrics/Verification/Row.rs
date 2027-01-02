//! # Performance::Metrics::Verification::Row: test and verification outcome metrics
//!
//! ## Contract
//!
//! - `Struct`: test and verification outcome metrics over stage telemetry, the shared `Validate::Incremental` ledger view and the test selection summary.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// Test and verification outcome metrics over stage telemetry, the shared
/// `Validate::Incremental` ledger view and the test selection summary.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Test selection vs execution counts, when a test plan was supplied.
	pub Test: Option<Test_Selection>,

	/// Test suite stage runs (`Maintain.Test`) observed in the trace.
	pub Test_Runs: u64,

	pub Test_Hits: u64,

	pub Test_Misses: u64,

	pub Test_Skips: u64,

	pub Test_Uncached: u64,

	pub Test_Failed: u64,

	pub Test_Changed: u64,

	pub Test_Wall_Millis: u64,

	pub Test_Hit_Wall_Millis: u64,

	pub Test_Rebuild_Wall_Millis: u64,

	pub Test_Why: Vec<Why_Row>,

	/// Test suite runs executed by the shard-parallel runner.
	pub Shard_Runs: u64,

	pub Shard_Failed: u64,

	pub Shard_Wall_Millis: u64,

	/// Scenario runner runs (`Maintain.Test` with the Scenario Cache owner).
	pub Scenario_Runs: u64,

	pub Scenario_Hits: u64,

	pub Scenario_Misses: u64,

	pub Scenario_Uncached: u64,

	pub Scenario_Failed: u64,

	pub Scenario_Wall_Millis: u64,

	pub Scenario_Rebuild_Wall_Millis: u64,

	/// Parallel shard lanes the caller reported for this run.
	pub Parallel_Lanes: u64,

	/// Shared verification ledger pass/report outcomes by stage family.
	pub Outcomes_Total: u64,

	pub Outcomes_Validate: u64,

	pub Outcomes_Gate: u64,

	pub Outcomes_Test: u64,

	pub Outcomes_Scenario: u64,

	pub Outcomes_Other: u64,

	/// Outcome cache decisions and pass/fail counts over the ledger rows.
	pub Outcomes_Hits: u64,

	pub Outcomes_Misses: u64,

	pub Outcomes_Repairs: u64,

	pub Outcomes_Skips: u64,

	pub Outcomes_Uncached: u64,

	pub Outcomes_Passed: u64,

	pub Outcomes_Failed: u64,

	/// Per-stage outcome counts sorted by stage for savings projections.
	pub Outcome_Stages: Vec<Outcome_Stage_Row>,

	/// Per-shard Store::Shard Merkle roots, in `Store::Shard::All` order.
	#[serde(default)]
	pub Shard_Roots: Vec<Shard_Root_Row>,

	/// Whole-store shard Merkle root, empty when no roots were supplied.
	#[serde(default)]
	pub Shard_Root_All: String,

	/// Per-shard provenance verification rows (roots plus
	/// `Maintain.Provenance.Shard.<Shard>` stage counts).
	#[serde(default)]
	pub Shard_Provenance: Vec<Shard_Provenance_Row>,

	/// Totals over `Shard_Provenance`.
	#[serde(default)]
	pub Shard_Provenance_Runs: u64,

	#[serde(default)]
	pub Shard_Provenance_Hits: u64,

	#[serde(default)]
	pub Shard_Provenance_Misses: u64,

	#[serde(default)]
	pub Shard_Provenance_Recomputed: u64,

	#[serde(default)]
	pub Shard_Provenance_Failed: u64,

	#[serde(default)]
	pub Shard_Provenance_Wall_Millis: u64,

	/// Process-local certificate outcome cache event counts, when observed.
	#[serde(default)]
	pub Certificate: Option<Certificate::Row>,

	/// Certificate outcome cache rows from the shared verification ledger
	/// (`Maintain.Validate.Certificate`).
	#[serde(default)]
	pub Certificate_Outcomes: Vec<Certificate_Outcome_Row>,

	/// Counts over `Certificate_Outcomes` current probe state.
	#[serde(default)]
	pub Certificate_Outcome_Hits: u64,

	#[serde(default)]
	pub Certificate_Outcome_Misses: u64,

	#[serde(default)]
	pub Certificate_Outcome_Passed: u64,

	#[serde(default)]
	pub Certificate_Outcome_Failed: u64,
}

use ::PerformanceDocumentation::Why_Row;
use crate::Performance::Metrics::Certificate;
use crate::Performance::Metrics::Selection::Test::Struct as Test_Selection;
use crate::Performance::Metrics::Verification::Certificate_Outcome::Struct as Certificate_Outcome_Row;
use crate::Performance::Metrics::Verification::Outcome_Stage::Struct as Outcome_Stage_Row;
use crate::Performance::Metrics::Verification::Shard_Provenance::Struct as Shard_Provenance_Row;
use crate::Performance::Metrics::Verification::Shard_Root::Struct as Shard_Root_Row;
