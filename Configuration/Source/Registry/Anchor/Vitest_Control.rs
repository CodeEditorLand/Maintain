//! # Registry::Anchor::Vitest_Control: VerificationMatrix vitest negative-control builder
//!
//! ## Contract
//!
//! - `Fn(Reference)`: builds one `Control_Kind::Vitest_Test` negative control.
//!
//! ## Limits
//!
//! - Builds the reference only; the owning registry row names the control.

/// Builds one vitest negative control anchor for a registry descriptor row.
pub const fn Fn(
	Reference: &'static str,
) -> ::VerificationMatrix::Model::Negative_Control {
	::VerificationMatrix::Model::Negative_Control {
		Kind: ::VerificationMatrix::Model::Control_Kind::Vitest_Test,

		Reference,
	}
}
