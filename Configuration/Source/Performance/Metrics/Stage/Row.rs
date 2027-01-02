//! # Performance::Metrics::Stage::Row: one (Stage, Owner) timing and cache outcome row
//!
//! ## Contract
//!
//! - `Struct`: one `(Stage, Owner)` timing and cache outcome row, its cache
//!   decisions, timings, peak memory and sorted why-rebuilt counts.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One `(Stage, Owner)` timing and cache outcome row.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Canonical stage identifier.
	pub Stage: String,

	/// Source owner that implements the stage.
	pub Owner: String,

	/// Stage runs observed.
	pub Runs: u64,

	/// Runs whose cache outcome was `Hit`.
	pub Hits: u64,

	/// Runs whose cache outcome was `Repair`.
	pub Repairs: u64,

	/// Runs whose cache outcome was `Miss`.
	pub Misses: u64,

	/// Runs whose cache outcome was `Skip`.
	pub Skips: u64,

	/// Runs whose cache outcome was `Uncached`.
	pub Uncached: u64,

	/// Runs that did not complete successfully.
	pub Failed: u64,

	/// Runs that changed an output byte or derived row.
	pub Changed: u64,

	/// Sum of wall milliseconds over every run.
	pub Wall_Millis: u64,

	/// Maximum wall milliseconds of one run.
	pub Wall_Millis_Max: u64,

	/// Sum of reported CPU milliseconds over every run.
	pub CPU_Millis: u64,

	/// Maximum reported peak working set in bytes.
	pub Peak_Memory_Max: u64,

	/// Sum of wall milliseconds of runs whose cache outcome was `Hit`.
	pub Hit_Wall_Millis: u64,

	/// Sum of wall milliseconds of runs that were not `Hit` (rebuilt or ran
	/// uncached).
	pub Rebuild_Wall_Millis: u64,

	/// Why-rebuilt counts sorted by reason.
	pub Why: Vec<Why_Row>,
}

use crate::Performance::Metrics::Why_Row::Why_Row;
