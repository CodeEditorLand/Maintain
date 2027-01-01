//! # Test::Identity::Capture::Support::Captured: The record this checkout produces.

/// The record this checkout produces.
pub(crate) fn Fn() -> IdentityIdentity {

	Capture::Fn(&crate::Support::InventoryOf::Fn(), Environment)
		.expect("the capture reads this package")
		.0
}

use Identity::{
	Capture,
	IdentityIdentity,
};

use crate::Support::Environment::Fn as Environment;
