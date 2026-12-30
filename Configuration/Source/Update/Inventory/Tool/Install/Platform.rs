//! # Update::Inventory::Tool::Install::Platform: The word the inventory files use to key an installer map for this platform.

/// The word the inventory files use to key an installer map for this platform.
pub(crate) fn Fn() -> &'static str { std::env::consts::OS }

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::{Command, Pool};

use crate::Update::Inventory::Require::{Kind, Package, Status, Struct};
