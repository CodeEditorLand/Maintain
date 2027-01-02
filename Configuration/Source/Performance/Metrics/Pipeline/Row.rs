//! # Performance::Metrics::Pipeline::Row: one Build::Pipeline report projection
//!
//! ## Contract
//!
//! - `Struct`: one `Build::Pipeline` DAG/checkpoint report projection: selection, pass flag, summary, typed savings and per-stage status rows; `From_Report` projects one report without recomputing statuses or savings.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// One `Build::Pipeline` DAG/checkpoint report projection: selection, pass
/// flag, summary, typed savings and per-stage status rows.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Selection label when the run came from a named CLI surface.
	pub Selection: Option<String>,

	/// Whether every selected stage passed.
	pub Passed: bool,

	/// Whether the run bypassed every checkpoint and nested verification cache
	/// (`Build::Pipeline::Report::Bypass`, full/release/forced runs).
	#[serde(default)]
	pub Bypass: bool,

	/// Verification-ledger prune summary projected from
	/// `Build::Pipeline::Report::Verification_Prune`, when maintenance ran in
	/// this run.
	#[serde(default)]
	pub Verification_Prune: Option<crate::Validate::Incremental::Prune_Report>,

	/// Impact closure counts projected from `Build::Pipeline::Report::Impact`,
	/// when the run carried selection context. This is pipeline run context;
	/// the unified `Selection.Impact` row remains owned by the caller's
	/// `Validate::Select` plan and is never fabricated from this field (so
	/// `selection.impact-*` budgets stay `None` for a trace-only pipeline
	/// emit, while `Pipeline::Row::Struct.Impact` carries the closure counts).
	#[serde(default)]
	pub Impact: Option<Impact_Selection>,

	/// Additive `shard_provenance` snapshot projected from
	/// `Build::Pipeline::Report::Shard_Provenance`; absent/null remains null.
	#[serde(default)]
	pub Shard_Provenance: Option<serde_json::Value>,

	/// Additive `certificate_outcomes` snapshot projected from
	/// `Build::Pipeline::Report::Certificate_Outcomes`; absent/null remains
	/// null.
	#[serde(default)]
	pub Certificate_Outcomes: Option<serde_json::Value>,

	/// One-line outcome summary.
	pub Summary: String,

	/// Status and cache-decision savings over this run.
	pub Savings: Pipeline_Savings,

	/// Per-stage outcomes in execution order.
	pub Stages: Vec<Pipeline_Stage_Row>,
}

impl Struct {
	/// Project one shared `Build::Pipeline::Report` into metrics rows without
	/// recomputing stage statuses or savings.
	pub fn From_Report(Report: &crate::Build::Pipeline::Report) -> Self {
		let Rows: Vec<Stage_Outcome_Row> = Report
			.Stages
			.iter()
			.map(|Each| {
				Stage_Outcome_Row {
					Cache: Each.Cache,

					Ran: Each.Status == crate::Build::Pipeline::Status::Ran,

					Resumed: Each.Status
						== crate::Build::Pipeline::Status::Resumed,

					Failed: Each.Status
						== crate::Build::Pipeline::Status::Failed,
				}
			})
			.collect();

		Struct {
			Selection: Report.Selection.map(|Each| Each.Label().to_string()),

			Passed: Report.Passed,

			Bypass: Report.Bypass,

			Verification_Prune: Report.Verification_Prune.clone(),

			Impact: Report.Impact.as_ref().map(Impact_Selection::From_Closure),

			Shard_Provenance: Report.Shard_Provenance.clone(),

			Certificate_Outcomes: Report.Certificate_Outcomes.clone(),

			Summary: Report.Summary(),

			Savings: Pipeline_Savings::From_Rows(&Rows),

			Stages: Report
				.Stages
				.iter()
				.map(|Each| {
					Pipeline_Stage_Row {
						Stage: Each.Stage.ID().to_string(),

						Label: Each.Stage.Label().to_string(),

						Status: Each.Status.Label().to_string(),

						Cache: Each
							.Cache
							.map(|Value| Value.As_Str().to_string()),

						Why: Each.Why.map(|Value| Value.As_Str().to_string()),

						Changed: Each.Changed,

						Detail: Each.Detail.clone(),
					}
				})
				.collect(),
		}
	}
}

use crate::Performance::Metrics::Pipeline::Savings::Struct as Pipeline_Savings;
use crate::Performance::Metrics::Pipeline::Stage_Row::Struct as Pipeline_Stage_Row;
use crate::Performance::Metrics::Report::Row::Struct as Report;
use crate::Performance::Metrics::Selection::Impact::Struct as Impact_Selection;
use crate::Performance::Metrics::Stage::Outcome_Row::Struct as Stage_Outcome_Row;
