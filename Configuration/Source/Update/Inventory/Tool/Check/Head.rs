//! # Update::Inventory::Tool::Check::Head: The program a probe names, or an empty string when it names none.

/// The program a probe names, or an empty string when it names none.
pub(crate) fn Fn(Args:&[String]) -> &str {
	match Args.first() {
		Some(First) => First.as_str(),

		None => "",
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
