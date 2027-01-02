//! # Build::Pipeline::Report: Shared outcome report for one pipeline run.
//!
//! ## Contract
//!
//! - `Struct`: shared outcome report for one pipeline run.
//! - Method leaves (`Ran`, `Resumed`, `Failed`, `Outcome`, `With_Impact`,
//!   `With_Verification_Prune`, `Summary`, `Cache_Savings`, `To_JSON`,
//!   `To_JSONL`) implement report projections.
//!
//! ## Limits
//!
//! - Declaration and method children only; each child owns its contract.

/// Shared outcome report for one pipeline run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// The selection that ran, when the run came from a named surface.
	pub Selection: Option<Selection>,

	/// One outcome per selected stage in execution order.
	pub Stages: Vec<Stage_Outcome>,

	/// Whether every selected stage passed.
	pub Passed: bool,

	/// Whether this run bypassed every checkpoint probe/record and nested
	/// verification cache (the `Run_Full` / `Run_Stages_Full` path used by
	/// `--Full` / `--Release` adapters); forced runs never resume a checkpoint
	/// and mark every ran stage `cache=uncached` / `why=cache-disabled`.
	pub Bypass: bool,

	/// Verification-ledger prune summary from this run's maintenance pass,
	/// when maintenance ran (`Run`/`Run_Stages` with `Force=false`);
	/// full/release bypass runs and deferred-maintenance callers
	/// (`Run_Stages_Deferred`) leave this `None` because they prune nothing
	/// here.
	pub Verification_Prune: Option<crate::Validate::Incremental::Prune_Report>,

	/// Impact closure context for this run, when known: named `Selection` runs
	/// carry the full closure from the one `Validate::Impact` owner;
	/// affected-subset runs (`Run_Stages`) leave this `None` unless the caller
	/// attaches its closure with `With_Impact`.
	pub Impact: Option<crate::Validate::Impact::Closure>,

	/// Additive `shard_provenance` report projection
	/// (`Provenance::Shard::Report_JSON`) snapshotted at the run root, when
	/// known; `None` projects as JSON null (unavailable telemetry).
	pub Shard_Provenance: Option<serde_json::Value>,

	/// Additive `certificate_outcomes` report projection
	/// (`Validate::Certificate::Outcomes_JSON`) snapshotted at the run root,
	/// when known; `None` projects as JSON null.
	pub Certificate_Outcomes: Option<serde_json::Value>,
}

pub mod Cache_Savings;

pub mod Failed;

pub mod Outcome;

pub mod Ran;

pub mod Resumed;

pub mod Summary;

pub mod To_JSON;

pub mod To_JSONL;

pub mod With_Impact;

pub mod With_Verification_Prune;

use crate::Build::Pipeline::{
	Selection::Enum as Selection,
	Stage_Outcome::Struct as Stage_Outcome,
};
