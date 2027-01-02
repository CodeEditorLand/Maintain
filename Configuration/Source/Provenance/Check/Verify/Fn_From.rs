//! # Provenance::Check::Verify::Fn_From: verify every provenance row and digest over an explicit ledger view

/// Verify every provenance row and digest over an explicit ledger view.
pub fn Fn(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,
) -> Result<Vec<Finding>, String> {
	let Snapshot = ::Generator::Provenance::Digest::Section::Open_Derived_Snapshot::Fn(Root);

	Fn_From_With::Fn(Root, Ledger, Snapshot.as_ref())
}

use std::path::Path;

use crate::Provenance::Check::Finding;

use super::Fn_From_With;
