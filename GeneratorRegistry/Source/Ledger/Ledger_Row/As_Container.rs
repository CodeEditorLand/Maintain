//! # GeneratorRegistry::Ledger::Ledger_Row::As_Container: wrap one Ledger_Row row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: returns the canonical `GeneratorRegistryLedgerRow` Container row (`Type`)
//!   carrying this row's identity key.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Ledger::Ledger_Row`; the parent owns the row contract.

impl super::Struct {
	/// Wraps this ledger row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(format!("Ledger/{}", self.ID), *self)
	}
}

use super::Type;
