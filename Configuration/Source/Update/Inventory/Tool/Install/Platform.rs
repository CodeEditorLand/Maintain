//! # Update::Inventory::Tool::Install::Platform: The word the inventory files use to key an installer map for this platform.

/// The word the inventory files use to key an installer map for this platform.
pub(crate) fn Fn() -> &'static str { std::env::consts::OS }

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Update::Inventory::Require::{Kind, Package, Status, Struct},
};
use ::Runtime::{
		Command,
		Pool,
	};
