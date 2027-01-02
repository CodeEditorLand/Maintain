//! # Performance::Metrics::Cache::Shard: one shard fact-cache compaction, GC and migration counters row
//!
//! ## Contract
//!
//! - `Struct`: one shard's fact-cache compaction, garbage-collection and
//!   migration counters from `Hosted::Cache::Metrics::Shard_Snapshot`;
//!   `From<&Shard_Snapshot>` projects one snapshot.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One shard's fact-cache compaction, garbage-collection and migration counters
/// from `Hosted::Cache::Metrics::Shard_Snapshot`.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Label: String,

	pub Compaction_Evaluations: u64,

	pub Compactions: u64,

	pub Compaction_No_Progress: u64,

	pub Compaction_Skipped: u64,

	pub Compaction_Failed: u64,

	pub Compaction_Reclaimed_Bytes: u64,

	pub Compaction_Last_Reclaimable_Bytes: u64,

	pub Compaction_Last_Reclaimed_Bytes: u64,

	pub Garbage_Removed: u64,

	pub Garbage_Errors: u64,

	pub Migration_Migrated: u64,

	pub Migration_Kept: u64,

	pub Migration_Undecodable: u64,

	pub Migration_Rolled_Back: u64,

	pub Migration_Index_Repaired: u64,

	pub Migration_Index_Removed: u64,

	pub Migration_Manifest_Repaired: u64,

	pub Corruption_Isolated: u64,
}

impl From<&Hosted::Cache::Metrics::Shard_Snapshot> for Struct {
	fn from(Value: &Hosted::Cache::Metrics::Shard_Snapshot) -> Self {
		Struct {
			Label: Value.Label.clone(),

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
		}
	}
}
