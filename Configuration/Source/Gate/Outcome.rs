//! # Gate::Outcome: One named gate result.
//!
//! ## Contract
//!
//! - `Struct`: One named gate result.
//!
//! ## Limits
//!
//! - One leaf of `Gate`; the parent module owns the shared contract.

pub mod New;

/// One named gate result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The check name.
	pub Name:String,

	/// Whether the check passed.
	pub Passed:bool,

	/// A short detail line.
	pub Detail:String,
}
