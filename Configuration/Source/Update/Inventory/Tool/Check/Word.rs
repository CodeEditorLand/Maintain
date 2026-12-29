//! # Update::Inventory::Tool::Check::Word: Word

pub(crate) fn Fn(Present:bool) -> &'static str {
	match Present {
		true => "ok",

		false => "missing",
	}
}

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
