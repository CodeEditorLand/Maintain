//! # Performance::Metrics::Budget::Evaluate_JSONL: deterministic additive JSONL projection of every budget verdict
//!
//! ## Contract
//!
//! - `Fn(&Report, &Baseline) -> String`: deterministic additive JSONL projection
//!   with one `kind=budget` line per row in `Rows::Fn()` order; rows without
//!   telemetry keep `evaluation: null`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// Deterministic additive JSONL projection: one `kind=budget` line per row in
/// `Rows::Fn()` order; rows without telemetry keep `evaluation: null`.
pub fn Fn(
	Report: &crate::Performance::Metrics::Report::Row::Struct,

	Baseline: &crate::Performance::Metrics::Report::Row::Struct,
) -> String {
	let Results = Evaluate(Report, Baseline);

	let mut Out = String::new();

	for Each in &Results {
		if let Some(Line) = crate::Performance::Metrics::Render::Line::Fn("budget", Row_JSON(Each)) {
			Out.push_str(&Line);

			Out.push('\n');
		}
	}

	Out
}

use crate::Performance::Metrics::Budget::Evaluate::Fn as Evaluate;
use crate::Performance::Metrics::Budget::Evaluate_JSON::Row_JSON::Fn as Row_JSON;
