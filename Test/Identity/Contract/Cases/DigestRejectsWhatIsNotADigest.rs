//! # Test::Identity::Contract::Cases::DigestRejectsWhatIsNotADigest: Assert `Digest::Type::Parse` refuses every non-digest shape and accepts a published digest.

/// Assert `Digest::Type::Parse` refuses every non-digest shape and accepts a
/// published digest.
#[test]
fn Fn() {

	assert!(Digest::Type::Parse("").is_none());

	assert!(Digest::Type::Parse("XYZ").is_none());

	assert!(Digest::Type::Parse(&"a".repeat(63)).is_none());

	assert!(Digest::Type::Parse(&"a".repeat(65)).is_none());

	assert!(Digest::Type::Parse(&"A".repeat(64)).is_none());

	assert!(Digest::Type::Parse("not-a-digest").is_none());

	let Text =
		"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36";

	assert_eq!(
		Digest::Type::Parse(Text).expect("the published digest parses").Text(),

		Text
	);
}

use Identity::Digest;
