//! # Test::Provenance::Coverage::CheckReportsTypedCoverageAndCertificateKinds: check reports typed coverage and certificate finding kinds.

/// Check reports typed coverage and certificate finding kinds.
#[test]
fn CheckReportsTypedCoverageAndCertificateKinds() {
	let Root = Scratch("typed-findings");

	let mut Ledger = Ledger(&Root);

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	Provenance::Manifest::Write(&Root, &Manifest).expect("write manifest");

	assert!(
		Provenance::Check::Fn_From(&Root, &Ledger)
			.expect("fresh check")
			.is_empty(),
		"fresh scratch has no findings"
	);

	// Outputs with no certificate and no gate: MissingCoverage.
	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Gate = String::new();
	});

	let Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("coverage check");

	assert!(
		Findings.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::MissingCoverage
				&& Each.ID == "Test.Generator"
		}),
		"outputs without certificate or gate are MissingCoverage: {Findings:?}"
	);

	// Restore the gate, declare a certificate that is not an output.
	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Gate = String::from("TestGate");

		Ledger.Generators[0].CertificatePolicy = String::from("Canonical");

		Ledger.Generators[0].Certificate =
			String::from("Element/Test/Certificate.json");
	});

	let Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("declaration check");

	assert!(
		Findings.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::CertificateNotDeclared
				&& Each.ID == "Test.Generator"
		}),
		"a certificate that is not a declared output is CertificateNotDeclared: \
		 {Findings:?}"
	);

	// Write a canonical certificate naming another generator: the ledger row
	// producer mismatch is a typed CertificateGenerator finding.
	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Other Producer",
		"1.0.0",
		"Test.Domain",
		"cargo run -q -p Maintain -- Test",
	);

	Write(
		&Root.join("Element/Test/Certificate.json"),
		&Hosted::Provenance::Emit::JSON(&Hosted::Provenance::Emit::Draft(
			&Generator,
			&Hosted::Derivation::Key::Of(&[b"typed-finding"]),
			&[],
		))
		.expect("certificate"),
	);

	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].Outputs = vec![
			String::from("Element/Test/Output.rs"),
			String::from("Element/Test/Certificate.json"),
		];
	});

	let Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("generator check");

	assert!(
		Findings.iter().any(|Each| {
			Each.Kind == Provenance::Check::Kind::CertificateGenerator
				&& Each.ID == "Test.Generator"
		}),
		"a certificate for another generator is CertificateGenerator: \
		 {Findings:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;

use crate::Support::Ledger::Ledger::Fn as Ledger;
use crate::Support::Ledger::Rewrite_Ledger::Fn as Rewrite_Ledger;
use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Ledger::Write::Fn as Write;
