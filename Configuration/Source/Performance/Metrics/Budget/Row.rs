//! # Performance::Metrics::Budget::Row: one relative budget row over a unified metrics value
//!
//! ## Contract
//!
//! - `Struct`: one closed budget row (`ID`, `Title`, `Unit`,
//!   `Regression_Basis_Points`, `Improvement_Basis_Points`); every threshold
//!   is relative basis points, never an absolute time, byte or count ceiling.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// One relative budget row over a unified metrics value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Stable budget identifier (`cache.miss-basis-points`,
	/// `stage.miss-count`, ...).
	pub ID: &'static str,

	/// Short human-readable title.
	pub Title: &'static str,

	/// Value unit (`basis-points`, `runs`, `milliseconds`, `bytes`,
	/// `entries`).
	pub Unit: &'static str,

	/// Relative growth above baseline that counts as a regression, in basis
	/// points.
	pub Regression_Basis_Points: u32,

	/// Relative decline below baseline that counts as an improvement, in basis
	/// points.
	pub Improvement_Basis_Points: u32,
}
