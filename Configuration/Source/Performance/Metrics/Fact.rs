//! # Performance::Metrics::Fact: fact scan counters and phase timings
//!
//! ## Contract
//!
//! - `Struct`: fact scan counters and phase timings from
//!   `Hosted::FactScan::Stats::Struct`; `From<&FactScanStatsRow>` projects one
//!   statistics row.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Fact scan counters and phase timings from `Hosted::FactScan::Stats::Struct`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Files: usize,

	pub Scanned: usize,

	pub Skipped: usize,

	pub Cached: usize,

	pub Parsed: usize,

	pub Symbols_Cached: usize,

	pub Symbols_Parsed: usize,

	pub Bytes_Read: u64,

	pub Bytes_Cached: u64,

	pub Cache_Writes: usize,

	pub Cache_Errors: usize,

	pub Pruned: usize,

	pub Index_Hits: usize,

	pub Index_Misses: usize,

	pub Index_Updates: usize,

	pub Manifest_Writes: usize,

	pub Removed: usize,

	pub Renamed: usize,

	pub Garbage_Collected: usize,

	pub Cache_Enabled: bool,

	pub Cache_Read_Only: bool,

	pub Threads: usize,

	pub Read_Ms: u64,

	pub Symbols_Ms: u64,

	pub Collect_Ms: u64,

	pub Merge_Ms: u64,
}

impl From<&Hosted::FactScan::Stats::FactScanStatsRow> for Struct {
	fn from(Value: &Hosted::FactScan::Stats::FactScanStatsRow) -> Self {
		Struct {
			Files: Value.Files,

			Scanned: Value.Scanned,

			Skipped: Value.Skipped,

			Cached: Value.Cached,

			Parsed: Value.Parsed,

			Symbols_Cached: Value.Symbols_Cached,

			Symbols_Parsed: Value.Symbols_Parsed,

			Bytes_Read: Value.Bytes_Read,

			Bytes_Cached: Value.Bytes_Cached,

			Cache_Writes: Value.Cache_Writes,

			Cache_Errors: Value.Cache_Errors,

			Pruned: Value.Pruned,

			Index_Hits: Value.Index_Hits,

			Index_Misses: Value.Index_Misses,

			Index_Updates: Value.Index_Updates,

			Manifest_Writes: Value.Manifest_Writes,

			Removed: Value.Removed,

			Renamed: Value.Renamed,

			Garbage_Collected: Value.Garbage_Collected,

			Cache_Enabled: Value.Cache_Enabled,

			Cache_Read_Only: Value.Cache_Read_Only,

			Threads: Value.Threads,

			Read_Ms: Value.Read_Ms.min(u64::MAX as u128) as u64,

			Symbols_Ms: Value.Symbols_Ms.min(u64::MAX as u128) as u64,

			Collect_Ms: Value.Collect_Ms.min(u64::MAX as u128) as u64,

			Merge_Ms: Value.Merge_Ms.min(u64::MAX as u128) as u64,
		}
	}
}
