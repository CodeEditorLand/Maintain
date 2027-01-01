//! # Test::Identity::Capture::Support::InventoryOf: The inventory of this package.

/// The inventory of this package.
pub(crate) fn Fn() -> Inventory::IdentityInventory {

	Inventory::Read::Fn(&crate::Support::Package::Fn())
		.expect("the inventory reads this package")
}

use Identity::{
	Capture,
	Inventory,
	IdentityIdentity,
};
