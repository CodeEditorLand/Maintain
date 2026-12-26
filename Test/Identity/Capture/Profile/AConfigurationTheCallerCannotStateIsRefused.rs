//! # Test::Identity::Capture::Profile::AConfigurationTheCallerCannotStateIsRefused: Assert the capture refuses when the caller states no configuration.

/// Assert the capture refuses when the caller states no configuration.
#[test]
fn Fn() {

	assert!(Capture::Fn(&crate::Support::InventoryOf::Fn(), |_| None).is_err());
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
