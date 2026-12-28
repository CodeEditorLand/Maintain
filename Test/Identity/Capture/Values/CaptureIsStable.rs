//! # Test::Identity::Capture::Values::CaptureIsStable: Assert two captures of this checkout produce equal domain digests and

/// Assert two captures of this checkout produce equal domain digests and
/// fingerprint.
#[test]
fn Fn() {

	let First = crate::Support::Captured::Fn();

	let Second = crate::Support::Captured::Fn();

	assert_eq!(First.Revision.Digest(), Second.Revision.Digest());

	assert_eq!(First.Dependency.Digest(), Second.Dependency.Digest());

	assert_eq!(First.Configuration.Digest(), Second.Configuration.Digest());

	assert_eq!(Fingerprint::Fn(&First), Fingerprint::Fn(&Second));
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
