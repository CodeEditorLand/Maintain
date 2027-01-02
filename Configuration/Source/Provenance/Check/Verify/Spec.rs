//! # Provenance::Check::Verify::Spec: one ledger row's provenance verification columns
//!
//! ## Contract
//!
//! - `Struct`: the provenance columns one non-retired ledger row declares
//!   (`ID`, `Producer`, `Version`, `Schema`, `Certificate`, `Regen`, `Policy`,
//!   `Certificate_Policy`, `Gate`, `Inputs`, `Outputs`) checked by
//!   `Validate_Metadata`, `Certificate_Check_Identity`, `Fn_From_With_Shards`
//!   and `Check_Recorded`.
//!
//! ## Limits
//!
//! - Crate-internal row view; the ledger rows stay owned by
//!   `Registry::Ledger`.

pub(super) struct Struct {
	pub(super) ID: String,

	pub(super) Producer: String,

	pub(super) Version: String,

	pub(super) Schema: String,

	pub(super) Certificate: String,

	pub(super) Regen: String,

	pub(super) Policy: String,

	pub(super) Certificate_Policy: String,

	pub(super) Gate: String,

	pub(super) Inputs: Vec<String>,

	pub(super) Outputs: Vec<String>,
}
