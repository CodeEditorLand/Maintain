//! # Update::Inventory::Tool::Check::Word: Word

pub(crate) fn Fn(Present:bool) -> &'static str {

	match Present {
		true => "ok",

		false => "missing",
	}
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
