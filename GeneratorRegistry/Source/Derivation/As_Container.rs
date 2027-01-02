//! # GeneratorRegistry::Derivation::As_Container: wrap one Derivation row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `GeneratorRegistryDerivation` Container row (`Type`)
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Derivation`; the parent owns the row contract.

impl super::Struct {
	/// Wraps this derivation row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(format!("Derivation/{}", self.ID), *self)
	}
}

use super::Type;
