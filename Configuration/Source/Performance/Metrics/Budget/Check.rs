//! # Performance::Metrics::Budget::Check: fail only on meaningful relative regressions
//!
//! ## Contract
//!
//! - `Fn(&Report, &Baseline) -> Result<(), String>`: fails only when a row is
//!   `Regressed`, naming the metric, baseline, measured, ratio and tolerance
//!   (at most the first eight rows plus a count of the rest).
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// Fail only on meaningful relative regressions; summarize every regressed row.
pub fn Fn(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Baseline: &crate::Performance::Metrics::Report::Row::Struct,
) -> Result<(), String> {
	let Results = Evaluate(Report, Baseline);

	let Regressions: Vec<&Result_Row> = Results
		.iter()
		.filter(|Each| {
			Each.Evaluation
				.as_ref()
				.is_some_and(Hosted::Stage::Budget::Evaluation::Is_Regression)
		})
		.collect();

	if Regressions.is_empty() {
		return Ok(());
	}

	let mut Parts: Vec<String> = Vec::new();

	for Each in Regressions.iter().take(8) {
		let Evaluation =
			Each.Evaluation.as_ref().expect("regressed row has evaluation");

		let Ratio = Evaluation
			.Ratio_Basis_Points
			.map(|Value| format!("{Value}bp"))
			.unwrap_or_else(|| String::from("-bp"));

		Parts.push(format!(
			"{} baseline={} measured={} ratio={} tolerance={}bp",
			Each.ID,
			Evaluation.Baseline,
			Evaluation.Measured,
			Ratio,
			Evaluation.Tolerance_Basis_Points
		));
	}

	let Extra = Regressions.len().saturating_sub(Parts.len());

	let Suffix =
		if Extra > 0 { format!("; +{Extra} more") } else { String::new() };

	Err(format!(
		"performance metrics regression(s): {}{Suffix}",
		Parts.join("; ")
	))
}

use crate::Performance::Metrics::Budget::Evaluate::Fn as Evaluate;
use crate::Performance::Metrics::Budget::Result_Row::Struct as Result_Row;
