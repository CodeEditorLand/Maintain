//! # Performance::Metrics::Scan: shared scanner cache decision counters
//!
//! ## Contract
//!
//! - `Struct`: shared scanner cache decision counters from
//!   `Hosted::Scan::Metrics::Snapshot`; `From<&Snapshot>` projects one
//!   snapshot.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Shared scanner cache decision counters from
/// `Hosted::Scan::Metrics::Snapshot`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub File_Hits: u64,

	pub File_Misses: u64,

	pub Text_Hits: u64,

	pub Text_Misses: u64,

	pub Parsed_Hits: u64,

	pub Parsed_Misses: u64,

	pub Parsed_Persisted_Hits: u64,

	pub Parsed_Persisted_Misses: u64,

	pub Parsed_Writes: u64,

	pub Parsed_Errors: u64,

	pub Directory_Hits: u64,

	pub Directory_Misses: u64,

	pub Directory_Persisted_Hits: u64,

	pub Directory_Persisted_Misses: u64,

	pub Directory_Writes: u64,

	pub Directory_Errors: u64,

	#[serde(default)]
	pub Gc_Runs: u64,

	#[serde(default)]
	pub Gc_Removed: u64,

	#[serde(default)]
	pub Gc_Kept: u64,

	#[serde(default)]
	pub Gc_Errors: u64,
}

impl From<&Hosted::Scan::Metrics::Snapshot> for Struct {
	fn from(Value: &Hosted::Scan::Metrics::Snapshot) -> Self {
		Struct {
			File_Hits: Value.File_Hits,

			File_Misses: Value.File_Misses,

			Text_Hits: Value.Text_Hits,

			Text_Misses: Value.Text_Misses,

			Parsed_Hits: Value.Parsed_Hits,

			Parsed_Misses: Value.Parsed_Misses,

			Parsed_Persisted_Hits: Value.Parsed_Persisted_Hits,

			Parsed_Persisted_Misses: Value.Parsed_Persisted_Misses,

			Parsed_Writes: Value.Parsed_Writes,

			Parsed_Errors: Value.Parsed_Errors,

			Directory_Hits: Value.Directory_Hits,

			Directory_Misses: Value.Directory_Misses,

			Directory_Persisted_Hits: Value.Directory_Persisted_Hits,

			Directory_Persisted_Misses: Value.Directory_Persisted_Misses,

			Directory_Writes: Value.Directory_Writes,

			Directory_Errors: Value.Directory_Errors,

			Gc_Runs: Value.Gc_Runs,

			Gc_Removed: Value.Gc_Removed,

			Gc_Kept: Value.Gc_Kept,

			Gc_Errors: Value.Gc_Errors,
		}
	}
}
