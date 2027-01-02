//! # Performance::Metrics::Verification::Shard_Provenance: one shard provenance verification counts row
//!
//! ## Contract
//!
//! - `Struct`: one shard's provenance verification counts from the
//!   `Maintain.Provenance.Shard.<Shard>` stage rows plus its Merkle root.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One shard's provenance verification counts from the
/// `Maintain.Provenance.Shard.<Shard>` stage rows plus its Merkle root.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Canonical `Store::Shard` name.
	pub Shard: String,

	/// Per-shard Merkle root, empty when no roots were supplied.
	pub Root: String,

	/// Verification runs observed for the shard.
	pub Runs: u64,

	/// Runs served by a recorded passing shard outcome.
	pub Hits: u64,

	/// Runs that missed and recomputed the shard body.
	pub Misses: u64,

	/// Runs executed uncached (full/release/recheck).
	pub Uncached: u64,

	/// Runs whose shard verification failed.
	pub Failed: u64,

	/// Runs that recomputed the shard body (`Runs - Hits`).
	pub Recomputed: u64,

	/// Sum of wall milliseconds over every shard run.
	pub Wall_Millis: u64,
}
