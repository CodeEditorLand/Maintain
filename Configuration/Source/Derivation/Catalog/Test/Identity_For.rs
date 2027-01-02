//! # Derivation::Catalog::Test::Identity_For: build the stage-cache identity for one derivation
//!
//! ## Contract
//!
//! - `Fn<D>(Derived, Machine) -> Hosted::Stage::Cache::Identity`: builds the maintain-derivation identity with input key and machine configuration digest.
//!
//! ## Limits
//!
//! - Test-only helper.

pub(super) fn Fn<D: Derivation_Domain>(
	Derived: &Hosted::Derivation::Outcome<D::Output>,

	Machine: &Machine,
) -> Hosted::Stage::Cache::Identity {
	Hosted::Stage::Cache::Identity::New(
		"maintain-derivation",
		D::ID,
		&format!("{}@{}", D::ID, D::VERSION),
	)
	.With_Input(&Derived.Key.0)
	.With_Configuration(
		&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
			("stage", "maintain-derivation"),
			("machine", Machine.Version()),
		]),
	)
}

use Hosted::Derivation::{Domain as Derivation_Domain, Machine};
