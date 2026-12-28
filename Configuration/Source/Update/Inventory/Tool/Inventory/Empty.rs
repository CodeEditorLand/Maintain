//! # Update::Inventory::Tool::Inventory::Empty: An inventory with nothing in it.

/// An inventory with nothing in it.
pub(crate) fn Fn() -> Struct {

	Struct { Binaries:Vec::new(), Packages:Vec::new() }
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::{
	Runtime::{
		Command,
		Error::{Enum, Result::Type},
		Pool,
	},
	Update::Inventory::Require::{Kind, Package, Status, Struct},
};
