//! # Provenance::Check::Model::Finding: one provenance finding with its exact regeneration step
//!
//! ## Contract
//!
//! - `Finding`: one named provenance problem: the owning ledger row `ID` (or
//!   `Shard` for a store-level shard finding), typed `Kind`, repository-relative
//!   `Path` the finding names (or empty), human-readable `Detail` with recorded
//!   and current values, and the exact `Regen` command for the owning row.
//! - `New`: build one finding from its borrowed identity, class, path, detail
//!   and regeneration command.
//!
//! ## Limits
//!
//! - Pure value shape; classification stays in `Kind` and checks in the
//!   checking leaves.

/// One provenance finding with its exact regeneration step.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Finding {
	/// Owning ledger row id, or `Shard` for a store-level shard finding.
	pub ID: String,

	/// Typed finding classification.
	pub Kind: Kind,

	/// Repository-relative path the finding names, or empty.
	pub Path: String,

	/// Human-readable detail with recorded and current values.
	pub Detail: String,

	/// Exact regeneration command for the owning row.
	pub Regen: String,
}

pub mod New;

use crate::Provenance::Check::Kind;
