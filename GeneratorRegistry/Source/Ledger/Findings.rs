//! # GeneratorRegistry::Ledger::Findings: committed ledger finding rows
//!
//! ## Contract
//!
//! - `Fn`: committed ledger finding rows.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Ledger`; the parent owns the shared contract.

/// Every report-mode overlap finding in committed generation-ledger order.
pub fn Fn() -> &'static [Ledger_Finding] {
	static ROWS: &[Ledger_Finding] = &[];

	ROWS
}

use crate::Ledger::Ledger_Finding::Struct as Ledger_Finding;
