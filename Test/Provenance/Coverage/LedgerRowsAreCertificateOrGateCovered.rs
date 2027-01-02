//! # Test::Provenance::Coverage::LedgerRowsAreCertificateOrGateCovered: every ledger row is certificate or gate covered.

/// Every ledger row is certificate or gate covered.
#[test]
fn LedgerRowsAreCertificateOrGateCovered() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.expect("Element directory")
		.parent()
		.expect("Land root")
		.to_path_buf();

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert!(
		Coverage.Uncovered.is_empty(),
		"every generated artifact row is certificate-covered, gate-covered or \
		 directive-only: {:?}",
		Coverage.Uncovered
	);

	assert!(
		Coverage.Certificate.Value()
			+ Coverage.Gate.Value()
			+ Coverage.Directive.Value()
			> 0
	);
}

use std::path::Path;

use LibraryMaintain::Provenance;
