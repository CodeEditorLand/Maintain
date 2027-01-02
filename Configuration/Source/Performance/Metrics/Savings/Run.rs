//! # Performance::Metrics::Savings::Run: per-run cache savings over prefixed stage rows
//!
//! ## Contract
//!
//! - `Fn(&Report::Row::Struct, Prefix) -> serde_json::Value`: per-run cache savings over stage rows whose `Stage` starts with `Prefix`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// Per-run cache savings over stage rows whose `Stage` starts with `Prefix`.
pub fn Fn(Report: &Report, Prefix: &str) -> serde_json::Value {
	let mut Counts = Stage_Cache_Counts::default();

	let mut Hit_Wall = 0u64;

	let mut Rebuild_Wall = 0u64;

	let mut Runs = 0u64;

	for Row in
		Report.Stages.iter().filter(|Each| Each.Stage.starts_with(Prefix))
	{
		Runs += Row.Runs;

		Counts.Add_Row(Row);

		Hit_Wall += Row.Hit_Wall_Millis;

		Rebuild_Wall += Row.Rebuild_Wall_Millis;
	}

	serde_json::json!({
		"failed":Counts.Failed.Value(),
		"hit_wall_millis":Hit_Wall,
		"hits":Counts.Hits.Value(),
		"misses":Counts.Misses.Value(),
		"prefix":Prefix,
		"rebuild_wall_millis":Rebuild_Wall,
		"repairs":Counts.Repairs.Value(),
		"runs":Runs,
		"skips":Counts.Skips.Value(),
		"uncached":Counts.Uncached.Value(),
	})
}

use crate::Performance::Metrics::Report::Row::Struct as Report;
use crate::Performance::Metrics::Stage::Cache_Counts::Struct as Stage_Cache_Counts;
