//! # Update::Inventory::Tool::Inventory::Empty: An inventory with nothing in it.

/// An inventory with nothing in it.
pub(crate) fn Fn() -> Struct {
	Struct { Binaries:Vec::new(), Packages:Vec::new() }
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::{Command, Pool};

use crate::Update::Inventory::Require::{Kind, Package, Status, Struct};
