//! # Test::Identity::Capture::Support::InventoryOf: The inventory of this package.

/// The inventory of this package.
pub(crate) fn Fn() -> Inventory::Struct {

	Inventory::Read::Fn(&crate::Support::Package::Fn())
		.expect("the inventory reads this package")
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
