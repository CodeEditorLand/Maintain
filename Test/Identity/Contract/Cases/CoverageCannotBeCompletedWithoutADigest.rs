//! # Test::Identity::Contract::Cases::CoverageCannotBeCompletedWithoutADigest: Assert deserialisation refuses coverage with a missing or invalid digest and coverage that carries a digest when it should not.

/// Assert deserialisation refuses coverage with a missing or invalid digest
/// and coverage that carries a digest when it should not.
#[test]
fn CoverageCannotBeCompletedWithoutADigest() {
	for Each in [
		r#"{"Digest":"","Coverage":"Complete"}"#,
		r#"{"Digest":"","Coverage":"Partial"}"#,
		r#"{"Digest":"not-a-digest","Coverage":"Complete"}"#,
		r#"{"Digest":"XYZ","Coverage":"Partial"}"#,
		r#"{"Digest":"","Coverage":"Maybe"}"#,
	] {
		assert!(
			serde_json::from_str::<Coverage::IdentityCoverageEnum>(Each)
				.is_err(),
			"{Each} is refused"
		);
	}

	for Each in [
		r#"{"Digest":"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36","Coverage":"Unresolved"}"#,
		r#"{"Digest":"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36","Coverage":"NotApplicable"}"#,
	] {
		assert!(
			serde_json::from_str::<Coverage::IdentityCoverageEnum>(Each)
				.is_err(),
			"{Each} is refused"
		);
	}

	assert!(serde_json::from_str::<Coverage::IdentityCoverageEnum>(
		r#"{"Digest":"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36","Coverage":"Complete"}"#,
	)
	.expect("a complete coverage with a digest parses").Digest().is_some());

	for Each in [
		r#"{"Digest":"","Coverage":"Unresolved"}"#,
		r#"{"Digest":"","Coverage":"NotApplicable"}"#,
	] {
		assert!(
			serde_json::from_str::<Coverage::IdentityCoverageEnum>(Each)
				.is_ok(),
			"{Each} parses"
		);
	}
}

use Identity::Coverage;
