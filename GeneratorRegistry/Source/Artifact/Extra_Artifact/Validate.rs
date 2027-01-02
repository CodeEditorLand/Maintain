//! # GeneratorRegistry::Artifact::Extra_Artifact::Validate: validate one Extra_Artifact row
//!
//! ## Contract
//!
//! - `Fn`: validates one `Extra_Artifact` row and returns an error string when a
//!   required field is missing or malformed.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Artifact::Extra_Artifact`; the parent owns the row contract.

/// Validates one declared extra artifact: its ledger row is required.
pub fn Fn(Body: &Extra_Artifact) -> Result<(), String> {
	Validate_Ledger_Row(&Body.Ledger)
}

use crate::Artifact::Extra_Artifact::Struct as Extra_Artifact;
use crate::Ledger::Ledger_Row::Validate::Fn as Validate_Ledger_Row;
