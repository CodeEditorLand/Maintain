//! # Performance::Metrics::Report::Fanout: build fan-out summary over observed stage rows
//!
//! ## Contract
//!
//! - `Struct`: build fan-out summary over the observed stage rows (`Stages`,
//!   `Owners`, `Runs`, `Failed`).
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Build fan-out summary over the observed stage rows.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Distinct stage identifiers observed.
	pub Stages: usize,

	/// Distinct source owners observed.
	pub Owners: usize,

	/// Total stage runs observed.
	pub Runs: u64,

	/// Stage runs that did not complete successfully.
	pub Failed: u64,
}
