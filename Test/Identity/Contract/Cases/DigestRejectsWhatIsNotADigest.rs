//! # Test::Identity::Contract::Cases::DigestRejectsWhatIsNotADigest: Assert `Digest::IdentityDigest::Parse` refuses every non-digest shape and accepts a published digest.

/// Assert `Digest::IdentityDigest::Parse` refuses every non-digest shape and
/// accepts a published digest.
#[test]
fn DigestRejectsWhatIsNotADigest() {
	assert!(Digest::IdentityDigest::Parse("").is_none());

	assert!(Digest::IdentityDigest::Parse("XYZ").is_none());

	assert!(Digest::IdentityDigest::Parse(&"a".repeat(63)).is_none());

	assert!(Digest::IdentityDigest::Parse(&"a".repeat(65)).is_none());

	assert!(Digest::IdentityDigest::Parse(&"A".repeat(64)).is_none());

	assert!(Digest::IdentityDigest::Parse("not-a-digest").is_none());

	let Text =
		"bc1fafb66b38e7099166b200aed76d483b6c1f7460c06d7402380aa24b768e36";

	assert_eq!(
		Digest::IdentityDigest::Parse(Text)
			.expect("the published digest parses")
			.Text(),
		Text
	);
}

use Identity::Digest;
