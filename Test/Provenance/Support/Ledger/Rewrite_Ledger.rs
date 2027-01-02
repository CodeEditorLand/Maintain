//! # Test::Provenance::Support::Ledger::Rewrite_Ledger: apply one mutation to a registry ledger row.

/// Apply one mutation to a registry ledger row.
pub(crate) fn Fn(
	Ledger: &mut LibraryMaintain::Registry::Ledger::RegistryLedgerRow,

	Mutate: impl FnOnce(&mut LibraryMaintain::Registry::Ledger::RegistryLedgerRow),
) {
	Mutate(Ledger);
}
