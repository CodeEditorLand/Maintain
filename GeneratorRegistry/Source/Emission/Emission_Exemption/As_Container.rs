//! # GeneratorRegistry::Emission::Emission_Exemption::As_Container: wrap one Emission_Exemption row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `GeneratorRegistryEmissionExemption` Container row (`Type`)
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission::Emission_Exemption`; the parent owns the row contract.

impl super::Struct {
	/// Wraps this exemption row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!(
				"EmissionExemption/{}:{}",
				self.Source,
				self.Pattern.Label()
			),
			*self,
		)
	}
}

use super::Type;
