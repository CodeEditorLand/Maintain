//! # Test::Identity::Contract::Cases::DigestIsValidatedAtTheDecodingBoundary: Assert serde rejects invalid digest strings and accepts a valid one.

/// Assert serde rejects invalid digest strings and accepts a valid one.
#[test]
fn Fn() {

	assert!(serde_json::from_str::<Digest::Type>("\"\"").is_err());

	assert!(
		serde_json::from_str::<Digest::Type>(&format!(
			"\"{}\"",

			"a".repeat(63)
		))
		.is_err()
	);

	assert!(serde_json::from_str::<Digest::Type>("\"not-a-digest\"").is_err());

	assert!(
		serde_json::from_str::<Digest::Type>(
			"\"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36\""
		)
		.is_ok()
	);
}

use Identity::Digest;
