//! # GeneratorRegistry::Ledger::Ledger_Row::Validate: validate one Ledger_Row row
//!
//! ## Contract
//!
//! - `Fn`: validates one `Ledger_Row` row and returns an error string when a
//!   required field is missing or malformed.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Ledger::Ledger_Row`; the parent owns the row contract.

/// Validates one ledger row: identity, domain, producer, source, version,
/// schema and Renderers are required.
pub fn Fn(Body: &Ledger_Row) -> Result<(), String> {
	if Body.ID.trim().is_empty()
		|| Body.Domain.trim().is_empty()
		|| Body.Producer.trim().is_empty()
		|| Body.Source.trim().is_empty()
		|| Body.Version.trim().is_empty()
		|| Body.Schema.trim().is_empty()
		|| Body.Renderers.is_empty()
	{
		return Err(format!(
			"generator-registry ledger row `{}`: ID, Domain, Producer, Source, Version, Schema and Renderers are required",
			Body.ID
		));
	}

	Ok(())
}

use crate::Ledger::Ledger_Row::Struct as Ledger_Row;
