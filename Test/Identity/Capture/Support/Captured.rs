//! # Test::Identity::Capture::Support::Captured: The record this checkout produces.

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

use crate::Support::Environment::Fn as Environment;

/// The record this checkout produces.
pub(crate) fn Fn() -> Struct {
	Capture::Fn(&crate::Support::InventoryOf::Fn(), Environment)
		.expect("the capture reads this package")
		.0
}
