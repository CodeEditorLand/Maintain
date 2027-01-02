//! # Performance::Metrics::Savings::Cache: cache reuse counts over the shared verification ledger rows
//!
//! ## Contract
//!
//! - `Fn(&Report::Row::Struct) -> serde_json::Value`: cache reuse counts over
//!   the shared verification ledger rows of one report.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Cache reuse counts over the shared verification ledger rows of one report.
pub fn Fn(Report: &Report) -> serde_json::Value {
	let (
		Total,
		Hits,
		Repairs,
		Misses,
		Skips,
		Uncached,
		Passed,
		Failed,
		By_Stage,
	) = match &Report.Verification {
		Some(Each) => {
			(
				Each.Outcomes_Total,
				Each.Outcomes_Hits,
				Each.Outcomes_Repairs,
				Each.Outcomes_Misses,
				Each.Outcomes_Skips,
				Each.Outcomes_Uncached,
				Each.Outcomes_Passed,
				Each.Outcomes_Failed,
				Each.Outcome_Stages.as_slice(),
			)
		},

		None => (0, 0, 0, 0, 0, 0, 0, 0, &[][..]),
	};

	let By_Stage: Vec<serde_json::Value> = By_Stage
		.iter()
		.map(|Each| {
			serde_json::json!({
				"hits":Each.Hits,
				"misses":Each.Misses,
				"passed":Each.Passed,
				"stage":Each.Stage,
				"total":Each.Total,
			})
		})
		.collect();

	serde_json::json!({
		"by_stage":By_Stage,
		"failed":Failed,
		"hits":Hits,
		"misses":Misses,
		"passed":Passed,
		"repairs":Repairs,
		"reused":Hits + Repairs,
		"skips":Skips,
		"total":Total,
		"uncached":Uncached,
	})
}

use crate::Performance::Metrics::Report::Row::Struct as Report;
