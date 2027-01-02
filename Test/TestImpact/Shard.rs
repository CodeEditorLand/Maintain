//! # Test::TestImpact::Shard: shard partition, lane and cache cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `ShardCacheOutcomesInvalidateWithTestAndOwnerChanges`,
//!   `ShardPartitionsAreDeterministicAndMemoryBounded`,
//!   `Shard_Lanes_Partition_Independent_Vitest_And_TypeScript_Suites`,
//!   `Shard_Run_Delegates_Unchanged_And_DryRun_Without_Spawning`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Shard/ShardCacheOutcomesInvalidateWithTestAndOwnerChanges.rs"]
pub mod ShardCacheOutcomesInvalidateWithTestAndOwnerChanges;

#[path = "Shard/ShardPartitionsAreDeterministicAndMemoryBounded.rs"]
pub mod ShardPartitionsAreDeterministicAndMemoryBounded;

#[path = "Shard/Shard_Lanes_Partition_Independent_Vitest_And_TypeScript_Suites.rs"]
pub mod Shard_Lanes_Partition_Independent_Vitest_And_TypeScript_Suites;

#[path = "Shard/Shard_Run_Delegates_Unchanged_And_DryRun_Without_Spawning.rs"]
pub mod Shard_Run_Delegates_Unchanged_And_DryRun_Without_Spawning;
