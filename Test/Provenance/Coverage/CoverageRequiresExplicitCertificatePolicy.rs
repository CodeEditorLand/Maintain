//! # Test::Provenance::Coverage::CoverageRequiresExplicitCertificatePolicy: coverage requires an explicit certificate policy.

/// Coverage requires an explicit certificate policy.
#[test]
fn CoverageRequiresExplicitCertificatePolicy() {
	let Root = Scratch("coverage-policy");

	let mut Ledger = Ledger(&Root);

	Rewrite_Ledger(&mut Ledger, |Ledger| {
		Ledger.Generators[0].CertificatePolicy = String::from("DirectiveOnly");
	});

	let Coverage =
		Provenance::Check::Coverage_From(&Root, &Ledger).expect("coverage");

	assert!(
		Coverage.Uncovered.iter().any(|Each| {
			Each.ID == "Test.Generator"
				&& Each.Kind == Provenance::Check::Kind::InvalidPolicy
		}),
		"a mismatched explicit CertificatePolicy is InvalidPolicy: {:?}",
		Coverage.Uncovered
	);

	let Findings =
		Provenance::Check::Fn_From(&Root, &Ledger).expect("coverage check");

	assert!(
		Findings.iter().any(|Each| {
			Each.ID == "Test.Generator"
				&& Each.Kind == Provenance::Check::Kind::InvalidPolicy
		}),
		"a mismatched explicit CertificatePolicy is InvalidPolicy: {Findings:?}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;

use crate::Support::Ledger::Ledger::Fn as Ledger;
use crate::Support::Ledger::Rewrite_Ledger::Fn as Rewrite_Ledger;
use crate::Support::Ledger::Scratch::Fn as Scratch;
