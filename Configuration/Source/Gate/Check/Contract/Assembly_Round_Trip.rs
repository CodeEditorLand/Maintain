//! # Gate::Check::Contract::RoundTrip::Assembly_Round_Trip: round-trip the assembly declaration through text and require equal normalised form and digest
//!
//! ## Contract
//!
//! - `Fn`: round-trip the assembly declaration through text and require equal
//!   normalised form and digest.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Contract`; the parent module owns the shared
//!   contract.

/// Round-trip the assembly declaration through text and require equal
/// normalised form and digest.
pub fn Fn() -> Result<(), String> {
	let Declaration = Assembly::Declaration();

	let Text = Declaration.Normalise().Text();

	let Parsed = Composite::Material::Assembly::MaterialAssembly::Parse(&Text)
		.ok_or_else(|| String::from("assembly text did not parse"))?;

	match Parsed == Declaration.Normalise()
		&& Parsed.Digest() == Declaration.Digest()
	{
		true => Ok(()),

		false => Err(String::from("assembly declaration did not round-trip")),
	}
}

use ::MaintainDeclaration::Assembly;
