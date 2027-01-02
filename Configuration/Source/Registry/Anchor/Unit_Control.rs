//! # Registry::Anchor::Unit_Control: VerificationMatrix unit negative-control builder
//!
//! ## Contract
//!
//! - `Fn(Reference)`: builds one `Control_Kind::Unit_Test` negative control.
//!
//! ## Limits
//!
//! - Builds the reference only; the owning registry row names the control.

/// Builds one unit-test negative control anchor for a registry descriptor row.
pub const fn Fn(
	Reference: &'static str,
) -> ::VerificationMatrix::Model::Negative_Control {
	::VerificationMatrix::Model::Negative_Control {
		Kind: ::VerificationMatrix::Model::Control_Kind::Unit_Test,

		Reference,
	}
}
