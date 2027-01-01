//! # Test::Identity::Capture::Digest::RevisionIsASixtyFourCharacterDigest: Assert the revision digest is 64 hexadecimal characters.

/// Assert the revision digest is 64 hexadecimal characters.
#[test]
fn RevisionIsASixtyFourCharacterDigest() {

	let Each = crate::Support::Captured::Fn();

	let Text = Each
		.Revision
		.Digest()
		.expect("a complete revision has a digest")
		.Text();

	assert_eq!(Text.len(), 64);

	assert!(Text.chars().all(|Each| Each.is_ascii_hexdigit()));
}

use Identity::{
	Capture,
	Digest,
};
