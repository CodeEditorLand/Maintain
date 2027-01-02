//! # Test::Provenance::Coverage::ProblemCodesMapToTypedFindingKinds: problem codes map to their typed finding kinds.

/// Problem codes map to their typed finding kinds.
#[test]
fn ProblemCodesMapToTypedFindingKinds() {
	use LibraryMaintain::Provenance::Check::Kind;

	assert_eq!(Kind::From_Problem_Code("StaleInput"), Kind::StaleInput);

	assert_eq!(Kind::From_Problem_Code("DriftedOutput"), Kind::DriftedOutput);

	assert_eq!(Kind::From_Problem_Code("MissingOutput"), Kind::MissingOutput);

	assert_eq!(
		Kind::From_Problem_Code("InvariantFailed"),
		Kind::InvariantFailed
	);

	assert_eq!(Kind::From_Problem_Code("KeyMismatch"), Kind::KeyMismatch);

	assert_eq!(Kind::From_Problem_Code("SomeDomainCode"), Kind::DomainFinding);

	assert_eq!(Kind::StaleInput.As_Str(), "StaleInput");

	assert_eq!(
		serde_json::to_string(&Kind::DriftedOutput).expect("kind json"),
		"\"DriftedOutput\""
	);
}
