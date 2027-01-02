//! # Registry::Derivation::Gate: one Gate::Derivation outcome descriptor
//!
//! ## Contract
//!
//! - `Struct`: gate name, description, typed VerificationMatrix coverage kind,
//!   owning source, test anchors, negative controls, root need, declared inputs
//!   and runner pointer.
//!
//! ## Limits
//!
//! - Metadata only; `Gate::Derivation::Fn` runs the pointers.

/// One `Gate::Derivation` outcome.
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

	/// Negative controls that prove this gate can fail.
	pub Negative_Controls:
		&'static [::VerificationMatrix::Model::Negative_Control],

	/// Whether the runner needs the resolved Land root.
	pub Needs_Root: bool,

	/// Explicit inputs that map changed files and generator rows to this gate.
	pub Inputs: &'static [Input_Declaration],

	pub Run: fn(&std::path::Path) -> Result<(), String>,
}

use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
