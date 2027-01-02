//! # Registry::Validator: one registered static validator descriptor
//!
//! ## Contract
//!
//! - `Struct`: validator name, description, typed VerificationMatrix coverage
//!   kind, owning source, test anchors, negative controls, declared inputs and
//!   runner pointer.
//!
//! ## Limits
//!
//! - Metadata only; `Validate::Run_Gated` runs the pointer.

/// One registered static validator.
#[derive(Clone, Copy)]
pub struct Struct {
	pub Name: &'static str,

	pub Description: &'static str,

	/// Typed invariant kind of the generated VerificationMatrix coverage row.
	pub Kind: ::VerificationMatrix::Model::Invariant_Kind,

	/// Owning source file for the generated VerificationMatrix coverage row.
	pub Source: &'static str,

	/// Rust unit-test anchors verified by the generated coverage row.
	pub Unit_Tests: &'static [::VerificationMatrix::Model::Test_Reference],

	/// Vitest test anchors verified by the generated coverage row.
	pub Vitest_Tests: &'static [::VerificationMatrix::Model::Test_Reference],

	/// Negative controls that prove this validator can fail.
	pub Negative_Controls:
		&'static [::VerificationMatrix::Model::Negative_Control],

	/// Explicit inputs that map changed files and generator rows to this
	/// validator.
	pub Inputs: &'static [Input_Declaration],

	pub Run: fn(
		&::ValidateModel::Options::ValidateModelOptionsRow,
	) -> ::ValidateModel::Report::Report,
}

use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
