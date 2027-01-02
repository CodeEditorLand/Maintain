//! # Test::Provenance::Coverage::CertificateCoveredRowCountsAsCertificateCovered: a certificate-covered row counts as certificate covered.

/// A certificate-covered row counts as certificate covered.
#[test]
fn CertificateCoveredRowCountsAsCertificateCovered() {
	let Root = Scratch("coverage-certificate");

	let mut Ledger = Ledger(&Root);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Test Producer",
		"1.0.0",
		"Test.Domain",
		"cargo run -q -p Maintain -- Test",
	);

	let Key = Hosted::Derivation::Key::Of(&[b"certificate-coverage"]);

	let Certificate = Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	Write(
		&Root.join("Element/Test/Certificate.json"),
		&Hosted::Provenance::Emit::JSON(&Certificate).expect("certificate"),
	);

	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Certificate =
			String::from("Element/Test/Certificate.json");

		Ledger.Generators[0].CertificatePolicy = String::from("Canonical");

		Ledger.Generators[0].Outputs = vec![
			String::from("Element/Test/Output.rs"),
			String::from("Element/Test/Certificate.json"),
		];
	});

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert_eq!(Coverage.Certificate.Value(), 1);

	assert_eq!(Coverage.Gate.Value(), 0);

	assert!(Coverage.Uncovered.is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;

use crate::Support::Ledger::Ledger::Fn as Ledger;
use crate::Support::Ledger::Rewrite_Ledger::Fn as Rewrite_Ledger;
use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Ledger::Write::Fn as Write;
