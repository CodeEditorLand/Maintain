//! # Performance::Metrics::Verification::Certificate_Outcome: one certificate outcome cache row
//!
//! ## Contract
//!
//! - `Struct`: one certificate outcome cache row from the shared verification
//!   ledger view.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One certificate outcome cache row from the shared verification ledger view.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Certificate path (slot name).
	pub Name: String,

	/// Current probe cache decision (`hit`, `miss`, `uncached`, ...).
	pub Cache: String,

	/// Current probe rebuild reason.
	pub Why: String,

	/// Whether the recorded outcome is current and reusable.
	pub Passed: bool,

	/// Input digest of the recorded certificate outcome identity.
	pub Input_Digest: String,

	/// Output digest of the recorded certificate outcome.
	pub Output_Digest: String,
}
