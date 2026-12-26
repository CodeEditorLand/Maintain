//! # Test::Identity::Capture::Profile::TheProfileMovesTheConfiguration: Assert changing the profile and optimisation level moves the configuration

/// Assert changing the profile and optimisation level moves the configuration
/// digest and fingerprint but not the revision.
#[test]
fn Fn() {

	let Release = crate::Support::Captured::Fn();

	let Debug = Capture::Fn(&crate::Support::InventoryOf::Fn(), |Name| {
		match Name {
			"PROFILE" => Some("debug".to_string()),

			"OPT_LEVEL" => Some("0".to_string()),

			_ => crate::Support::Environment::Fn(Name),
		}
	})
	.expect("the capture reads this package")
	.0;

	assert_ne!(Release.Configuration.Digest(), Debug.Configuration.Digest());

	assert_ne!(Fingerprint::Fn(&Release), Fingerprint::Fn(&Debug));

	assert_eq!(Release.Revision.Digest(), Debug.Revision.Digest());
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
