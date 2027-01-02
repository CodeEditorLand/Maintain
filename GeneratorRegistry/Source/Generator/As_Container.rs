//! # GeneratorRegistry::Generator::As_Container: wrap one Generator row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `GeneratorRegistryGenerator` Container row (`Type`)
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Generator`; the parent owns the row contract.

impl super::Struct {
	/// Wraps this generator row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(format!("Generator/{}", self.ID), *self)
	}
}

use super::Type;
