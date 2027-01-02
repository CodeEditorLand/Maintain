//! # GeneratorRegistry::Ledger::Ledger_Finding::As_Container: wrap one Ledger_Finding row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `GeneratorRegistryFinding` Container row (`Type`)
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Ledger::Ledger_Finding`; the parent owns the row contract.

impl super::Struct {
	/// Wraps this ledger finding row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(format!("Finding/{}", self.ID), *self)
	}
}

use super::Type;
