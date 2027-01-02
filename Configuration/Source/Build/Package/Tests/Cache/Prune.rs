//! # Build::Package::Tests::Cache::Prune: tests of bounded package cache pruning and accounting

pub mod Package_Cache_Prune_Combines_Pruned_And_Corrupt_Accounting;

pub mod Package_Cache_Prune_Counts_Payload_And_Envelope_Corruption_Together;

pub mod Package_Cache_Prune_Evicts_Shape_Invalid_Markers;

pub mod Package_Cache_Prune_Preserves_Manifest_Checksum_Reuse;

pub mod Package_Cache_Prune_With_Dead_Extra_Predicate;

pub mod Package_Cache_Prune_With_Dead_Extra_Then_Cap;

pub mod Package_Cache_Prunes_Stale_Corrupt_And_Excess_Entries;
