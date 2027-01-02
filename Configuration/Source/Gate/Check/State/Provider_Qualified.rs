//! # Gate::Check::State::Checks::Provider_Qualified: Check a qualified provider and require the provider list to be qualified.
//!
//! ## Contract
//!
//! - `Fn`: Check a qualified provider and require the provider list to be
//!   qualified.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::State`; the parent module owns the shared
//!   contract.

/// Check a qualified provider and require the provider list to be qualified.
pub fn Fn() -> Result<(), String> {
	let Qualification =
		Composite::Material::Provider::Qualification::ProviderQualification::New(
			"Notation/Seal",

			"gate:receipt",
		);

	Qualification.Check()?;

	let Provider =
		Composite::Material::Provider::Provider::ProviderProvider::New(
			"GateProvider",
			"Notation/Seal",
			"Maintain::Gate",
			Qualification,
		);

	Provider.Check()?;

	Composite::Material::Provider::Providers_Qualified::Fn(&[Provider])
}
