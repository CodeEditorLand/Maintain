//! # Test::Identity::Capture::Digest::RevisionIsASixtyFourCharacterDigest: Assert the revision digest is 64 hexadecimal characters.

/// Assert the revision digest is 64 hexadecimal characters.
#[test]
fn Fn() {

	let Each = crate::Support::Captured::Fn();

	let Text = Each
		.Revision
		.Digest()
		.expect("a complete revision has a digest")
		.Text();

	assert_eq!(Text.len(), 64);

	assert!(Text.chars().all(|Each| Each.is_ascii_hexdigit()));
}

use std::cell::RefCell;

use Identity::{
	Capture,
	Configuration,
	Coverage,
	Dependency,
	Digest,
	Error,
	Fingerprint,
	Inventory,
	Profile,
	Schema,
	Snapshot,
	Struct,
};
