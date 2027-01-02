//! # Registry::Anchor::Test: VerificationMatrix unit-test anchor builder
//!
//! ## Contract
//!
//! - `Fn(Path, Name)`: builds one `VerificationMatrix::Model::Test_Reference`.
//!
//! ## Limits
//!
//! - Builds the reference only; the owning registry row names the test.

/// Builds one VerificationMatrix test anchor for a registry descriptor row.
pub const fn Fn(
	Path: &'static str,

	Name: &'static str,
) -> ::VerificationMatrix::Model::Test_Reference {
	::VerificationMatrix::Model::Test_Reference { Path, Name }
}
