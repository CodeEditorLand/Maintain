//! # GeneratorRegistry::Owner::As_Container: wrap one Owner row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `GeneratorRegistryOwner` Container row (`Type`)
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Owner`; the parent owns the row contract.

impl super::Struct {
	/// Wraps this owner row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(format!("Owner/{}", self.Name), *self)
	}
}

use super::Type;
