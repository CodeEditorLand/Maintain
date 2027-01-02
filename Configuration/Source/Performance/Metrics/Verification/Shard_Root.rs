//! # Performance::Metrics::Verification::Shard_Root: one Store::Shard Merkle root row
//!
//! ## Contract
//!
//! - `Struct`: one `Store::Shard` Merkle root row (`Shard`, `Root`).
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One Store::Shard's Merkle root row.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Canonical `Store::Shard` name.
	pub Shard: String,

	/// Per-shard Merkle root over the shard's sorted member leaves.
	pub Root: String,
}
