//! # Test::Provenance::Coverage::GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild: the gate-only coverage policy is explicit for DecisionPolicy, StateAuthority and TestBuild.

/// The gate-only coverage policy is explicit for DecisionPolicy, StateAuthority and TestBuild.
#[test]
fn GateOnlyCoveragePolicyIsExplicitForDecisionPolicyStateAuthorityAndTestBuild()
{
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.expect("Element directory")
		.parent()
		.expect("Land root")
		.to_path_buf();

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	for ID in [
		"Maintain.DecisionPolicy",
		"Maintain.StateAuthority",
		"Maintain.TestBuildContract",
	] {
		let Row = Ledger
			.Artifacts
			.iter()
			.find(|Each| Each.ID == ID)
			.unwrap_or_else(|| panic!("ledger row {ID}"));

		assert_eq!(
			Row.CertificatePolicy, "GateOnly",
			"{ID} must declare explicit GateOnly CertificatePolicy"
		);

		assert_eq!(Row.Certificate, "", "{ID} has no certificate");

		assert!(!Row.Gate.is_empty(), "{ID} names its gate");
	}
}

use std::path::Path;
