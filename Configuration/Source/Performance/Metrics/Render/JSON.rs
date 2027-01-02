//! # Performance::Metrics::Render::JSON: deterministic pretty JSON report
//!
//! ## Contract
//!
//! - `Fn(&Report::Row::Struct) -> String`: deterministic pretty JSON with a
//!   trailing newline.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Deterministic pretty JSON with a trailing newline.
pub fn Fn(Report: &Report) -> String {
	let mut Text = serde_json::to_string_pretty(Report)
		.unwrap_or_else(|_| String::from("{}"));

	Text.push('\n');

	Text
}

use crate::Performance::Metrics::Report::Row::Struct as Report;
