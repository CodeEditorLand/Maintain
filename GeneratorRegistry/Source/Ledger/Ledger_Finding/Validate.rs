//! # GeneratorRegistry::Ledger::Ledger_Finding::Validate: validate one Ledger_Finding row
//!
//! ## Contract
//!
//! - `Fn`: validates one `Ledger_Finding` row and returns an error string when a
//!   required field is missing or malformed.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Ledger::Ledger_Finding`; the parent owns the row contract.

/// Validates one ledger finding row: ID, Detail and Mode=Report are required.
pub fn Fn(Body: &Ledger_Finding) -> Result<(), String> {
	if Body.ID.trim().is_empty()
		|| Body.Detail.trim().is_empty()
		|| Body.Mode != "Report"
	{
		return Err(format!(
			"generator-registry finding `{}`: ID, Detail and Mode=Report are required",
			Body.ID
		));
	}

	Ok(())
}

use crate::Ledger::Ledger_Finding::Struct as Ledger_Finding;
