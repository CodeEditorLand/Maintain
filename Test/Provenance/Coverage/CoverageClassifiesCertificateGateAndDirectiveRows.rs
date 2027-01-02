//! # Test::Provenance::Coverage::CoverageClassifiesCertificateGateAndDirectiveRows: coverage classifies certificate, gate and directive ledger rows.

/// Coverage classifies certificate, gate and directive ledger rows.
#[test]
fn CoverageClassifiesCertificateGateAndDirectiveRows() {
	let Root = Scratch("coverage");

	let mut Ledger = Ledger(&Root);

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert_eq!(Coverage.Certificate.Value(), 0);

	assert_eq!(Coverage.Gate.Value(), 1);

	assert_eq!(Coverage.Directive.Value(), 0);

	assert!(Coverage.Uncovered.is_empty());

	// A directive-only row emits nothing and needs no certificate or gate.
	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Artifacts = vec![
			LibraryMaintain::Registry::Ledger::Artifact::LedgerArtifactRow {
				ID: String::from("Test.Directive"),

				Domain: String::from("Test"),

				Producer: String::from("Test Producer"),

				Source: String::from("Element/Test/Source.rs"),

				Version: String::from("1.0.0"),

				Schema: String::from("Land.Test/1"),

				Inputs: vec![String::from("Element/Test/Input.txt")],

				Outputs: Vec::new(),

				Regen: String::from("cargo run -q -p Maintain -- Test"),

				Policy: String::from("DirectiveOnly"),

				CertificatePolicy: String::from("DirectiveOnly"),

				..Default::default()
			},
		];
	});

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert_eq!(Coverage.Directive.Value(), 1);

	assert!(Coverage.Uncovered.is_empty());

	// A row that emits outputs with neither certificate nor gate is uncovered.
	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Artifacts = vec![
			LibraryMaintain::Registry::Ledger::Artifact::LedgerArtifactRow {
				ID: String::from("Test.Uncovered"),

				Domain: String::from("Test"),

				Producer: String::from("Test Producer"),

				Source: String::from("Element/Test/Source.rs"),

				Version: String::from("1.0.0"),

				Schema: String::from("Land.Test/1"),

				Inputs: vec![String::from("Element/Test/Input.txt")],

				Outputs: vec![String::from("Element/Test/Output.rs")],

				Regen: String::from("cargo run -q -p Maintain -- Test"),

				Policy: String::from("CheckedIn"),

				CertificatePolicy: String::new(),

				Gate: String::new(),

				..Default::default()
			},
		];
	});

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert_eq!(Coverage.Uncovered.len(), 1);

	assert_eq!(Coverage.Uncovered[0].ID, "Test.Uncovered");

	assert_eq!(
		Coverage.Uncovered[0].Kind,
		Provenance::Check::Kind::MissingCoverage
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;

use crate::Support::Ledger::Ledger::Fn as Ledger;
use crate::Support::Ledger::Rewrite_Ledger::Fn as Rewrite_Ledger;
use crate::Support::Ledger::Scratch::Fn as Scratch;
