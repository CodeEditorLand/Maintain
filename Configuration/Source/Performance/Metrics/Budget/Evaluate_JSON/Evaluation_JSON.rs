//! # Performance::Metrics::Budget::Evaluate_JSON::Evaluation_JSON: additive JSON projection of one budget evaluation
//!
//! ## Contract
//!
//! - `Fn(&Hosted::Stage::Budget::Evaluation) -> serde_json::Value`: additive JSON
//!   projection of one stage budget evaluation.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// Additive JSON projection of one stage budget evaluation.
pub(super) fn Fn(
	Evaluation: &Hosted::Stage::Budget::Evaluation,
) -> serde_json::Value {
	serde_json::json!({
		"baseline": Evaluation.Baseline,
		"baseline_samples": Evaluation.Baseline_Samples,
		"delta_basis_points": Evaluation.Delta_Basis_Points,
		"measured": Evaluation.Measured,
		"measured_samples": Evaluation.Measured_Samples,
		"ratio_basis_points": Evaluation.Ratio_Basis_Points,
		"tolerance_basis_points": Evaluation.Tolerance_Basis_Points,
		"verdict": Evaluation.Verdict.As_Str(),
	})
}
