//! # GeneratorRegistry::Artifact::Extra_Artifact::As_Container: wrap one Extra_Artifact row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `GeneratorRegistryExtraArtifact` Container row (`Type`)
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Artifact::Extra_Artifact`; the parent owns the row contract.

impl super::Struct {
	/// Wraps this extra artifact row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("Artifact/{}", self.Ledger.ID),
			*self,
		)
	}
}

use super::Type;
