//! # Update::Inventory::Tool::Install::Platform: The word the inventory files use to key an installer map for this platform.

/// The word the inventory files use to key an installer map for this platform.
pub(crate) fn Fn() -> &'static str { std::env::consts::OS }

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
