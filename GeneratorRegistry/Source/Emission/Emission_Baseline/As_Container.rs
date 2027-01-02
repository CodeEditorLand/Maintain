//! # GeneratorRegistry::Emission::Emission_Baseline::As_Container: wrap one Emission_Baseline row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `GeneratorRegistryEmissionBaseline` Container row (`Type`)
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Emission::Emission_Baseline`; the parent owns the row contract.

impl super::Struct {
	/// Wraps this baseline row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!(
				"EmissionBaseline/{}:{}",
				self.Source,
				self.Pattern.Label()
			),
			*self,
		)
	}
}

use super::Type;
