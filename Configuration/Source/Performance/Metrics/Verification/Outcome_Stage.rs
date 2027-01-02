//! # Performance::Metrics::Verification::Outcome_Stage: one stage verification outcome counts row
//!
//! ## Contract
//!
//! - `Struct`: one stage's shared verification outcome counts for cache savings
//!   projections.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One stage's shared verification outcome counts for cache savings
/// projections.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Stage: String,

	pub Total: u64,

	pub Hits: u64,

	pub Misses: u64,

	pub Passed: u64,
}
