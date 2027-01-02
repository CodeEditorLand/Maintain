//! # Performance::Metrics::Cache::Row: shared process-local cache and compaction decision counters
//!
//! ## Contract
//!
//! - `Struct`: shared process-local cache and compaction decision counters from
//!   `Hosted::Cache::Metrics`, with per-shard rows; `From<&Snapshot>` projects
//!   one snapshot.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Shared process-local cache and compaction decision counters from
/// `Hosted::Cache::Metrics` (the one counter set every cache consumer records).
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Hits: u64,

	pub Misses: u64,

	pub Repairs: u64,

	pub Skips: u64,

	pub Writes: u64,

	pub Evicted: u64,

	pub Expired: u64,

	pub Corrupt: u64,

	pub Corrupt_Removed: u64,

	pub Temps: u64,

	pub Objects: u64,

	pub Leased_Refused: u64,

	pub Locked_Refused: u64,

	pub Pruned: u64,

	pub Compaction_Evaluations: u64,

	pub Compactions: u64,

	pub Compaction_No_Progress: u64,

	pub Compaction_Skipped: u64,

	pub Compaction_Failed: u64,

	pub Compaction_Reclaimed_Bytes: u64,

	pub Compaction_Last_Reclaimable_Bytes: u64,

	pub Compaction_Last_Reclaimed_Bytes: u64,

	#[serde(default)]
	pub Garbage_Removed: u64,

	#[serde(default)]
	pub Garbage_Errors: u64,

	#[serde(default)]
	pub Migration_Migrated: u64,

	#[serde(default)]
	pub Migration_Kept: u64,

	#[serde(default)]
	pub Migration_Undecodable: u64,

	#[serde(default)]
	pub Migration_Rolled_Back: u64,

	#[serde(default)]
	pub Migration_Index_Repaired: u64,

	#[serde(default)]
	pub Migration_Index_Removed: u64,

	#[serde(default)]
	pub Migration_Manifest_Repaired: u64,

	#[serde(default)]
	pub Corruption_Isolated: u64,

	/// Per-shard fact-cache compaction/GC/migration rows, sorted by label.
	#[serde(default)]
	pub Shards: Vec<Cache_Shard_Row>,
}

impl From<&Hosted::Cache::Metrics::Snapshot> for Struct {
	fn from(Value: &Hosted::Cache::Metrics::Snapshot) -> Self {
		Struct {
			Hits: Value.Hits,

			Misses: Value.Misses,

			Repairs: Value.Repairs,

			Skips: Value.Skips,

			Writes: Value.Writes,

			Evicted: Value.Evicted,

			Expired: Value.Expired,

			Corrupt: Value.Corrupt,

			Corrupt_Removed: Value.Corrupt_Removed,

			Temps: Value.Temps,

			Objects: Value.Objects,

			Leased_Refused: Value.Leased_Refused,

			Locked_Refused: Value.Locked_Refused,

			Pruned: Value.Pruned,

			Compaction_Evaluations: Value.Compaction_Evaluations,

			Compactions: Value.Compactions,

			Compaction_No_Progress: Value.Compaction_No_Progress,

			Compaction_Skipped: Value.Compaction_Skipped,

			Compaction_Failed: Value.Compaction_Failed,

			Compaction_Reclaimed_Bytes: Value.Compaction_Reclaimed_Bytes,

			Compaction_Last_Reclaimable_Bytes: Value
				.Compaction_Last_Reclaimable_Bytes,

			Compaction_Last_Reclaimed_Bytes: Value
				.Compaction_Last_Reclaimed_Bytes,

			Garbage_Removed: Value.Garbage_Removed,

			Garbage_Errors: Value.Garbage_Errors,

			Migration_Migrated: Value.Migration_Migrated,

			Migration_Kept: Value.Migration_Kept,

			Migration_Undecodable: Value.Migration_Undecodable,

			Migration_Rolled_Back: Value.Migration_Rolled_Back,

			Migration_Index_Repaired: Value.Migration_Index_Repaired,

			Migration_Index_Removed: Value.Migration_Index_Removed,

			Migration_Manifest_Repaired: Value.Migration_Manifest_Repaired,

			Corruption_Isolated: Value.Corruption_Isolated,

			Shards: Vec::new(),
		}
	}
}

use crate::Performance::Metrics::Cache::Shard::Struct as Cache_Shard_Row;
