//! # Build::Pipeline::Stage_Result: What one stage body reports on success.
//!
//! ## Contract
//!
//! - `Struct`: what one stage body reports on success.
//! - `New` constructs one successful stage result.
//!
//! ## Limits
//!
//! - Declaration and method children only; each child owns its contract.

/// What one stage body reports on success.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Whether the stage changed any artifact or row.
	pub Changed: bool,

	/// Human-readable detail for the shared outcome report.
	pub Detail: String,
}

pub mod New;
