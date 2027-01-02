//! # Test::Identity::Capture::Values::CaptureIsStable: assert two captures of this checkout produce equal domain digests and fingerprint

/// Assert two captures of this checkout produce equal domain digests and
/// fingerprint.
#[test]
fn CaptureIsStable() {
	let First = crate::Support::Captured::Fn();

	let Second = crate::Support::Captured::Fn();

	assert_eq!(First.Revision.Digest(), Second.Revision.Digest());

	assert_eq!(First.Dependency.Digest(), Second.Dependency.Digest());

	assert_eq!(First.Configuration.Digest(), Second.Configuration.Digest());

	assert_eq!(Fingerprint::Fn(&First), Fingerprint::Fn(&Second));
}

use Identity::{Capture, Configuration, Dependency, Digest, Fingerprint};
