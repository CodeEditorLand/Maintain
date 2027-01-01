//! # Test::Identity::Capture::Profile::AConfigurationTheCallerCannotStateIsRefused: Assert the capture refuses when the caller states no configuration.

/// Assert the capture refuses when the caller states no configuration.
#[test]
fn AConfigurationTheCallerCannotStateIsRefused() {

	assert!(Capture::Fn(&crate::Support::InventoryOf::Fn(), |_| None).is_err());
}

use Identity::{
	Capture,
	Profile,
};
