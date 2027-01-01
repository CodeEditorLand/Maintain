//! # Update::Inventory::Tool::Inventory::Empty: An inventory with nothing in it.

/// An inventory with nothing in it.
pub(crate) fn Fn() -> InventoryRequire {

	InventoryRequire { Binaries:Vec::new(), Packages:Vec::new() }
}

use crate::Update::Inventory::Require::{
	Kind,
	InventoryRequire,
};
