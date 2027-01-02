//! # Performance::Metrics::Budget::Evaluate_JSON: deterministic additive JSON projection of every budget verdict
//!
//! ## Contract
//!
//! - `Fn(&Report, &Baseline) -> serde_json::Value`: deterministic additive JSON
//!   projection of every budget verdict (`Land.PerformanceBudgetVerdicts/1`).
//! - `Evaluation_JSON` and `Row_JSON`: private child leaves projecting one
//!   stage evaluation and one evaluated row; `Row_JSON` is shared with
//!   `Evaluate_JSONL`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

pub(super) mod Evaluation_JSON;

pub(crate) mod Row_JSON;

/// Deterministic additive JSON projection of every budget verdict.
pub fn Fn(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Baseline: &crate::Performance::Metrics::Report::Row::Struct,
) -> serde_json::Value {
	let Results = Evaluate(Report, Baseline);

	let mut Improved = 0u64;

	let mut Within = 0u64;

	let mut Regressed = 0u64;

	let mut Incomparable = 0u64;

	let mut Evaluated = 0u64;

	let mut Rows_JSON: Vec<serde_json::Value> =
		Vec::with_capacity(Results.len());

	for Each in &Results {
		match Each.Evaluation.as_ref() {
			Some(Evaluation) => {
				Evaluated += 1;

				match Evaluation.Verdict {
					Hosted::Stage::Budget::Verdict::Improved => Improved += 1,

					Hosted::Stage::Budget::Verdict::Within => Within += 1,

					Hosted::Stage::Budget::Verdict::Regressed => Regressed += 1,

					Hosted::Stage::Budget::Verdict::Incomparable => {
						Incomparable += 1
					},
				}
			},

			None => Incomparable += 1,
		}

		Rows_JSON.push(Row_JSON(Each));
	}

	let Comparable = Improved + Within + Regressed;

	serde_json::json!({
		"rows": Rows_JSON,
		"schema": Verdicts_Schema,
		"summary": {
			"comparable": Comparable,
			"evaluated": Evaluated,
			"improved": Improved,
			"incomparable": Incomparable,
			"regressed": Regressed,
			"rows": Results.len(),
			"within": Within,
		},
	})
}

use self::Row_JSON::Fn as Row_JSON;

use crate::Performance::Metrics::Budget::Evaluate::Fn as Evaluate;
use crate::Performance::Metrics::Budget::Verdicts_Schema::Const as Verdicts_Schema;
