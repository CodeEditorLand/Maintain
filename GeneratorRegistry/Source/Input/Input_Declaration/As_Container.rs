//! # GeneratorRegistry::Input::Input_Declaration::As_Container: wrap one Input_Declaration row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `GeneratorRegistryInputDeclaration` Container row (`Type`)
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Input::Input_Declaration`; the parent owns the row contract.

impl super::Struct {
	/// Wraps this input declaration as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("Input:{}:{}", self.Kind.Label(), self.Value),
			*self,
		)
	}
}

use super::Type;
