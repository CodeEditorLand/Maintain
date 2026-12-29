//! # Script::Command::Profile::Tables::Header: The three-line heading every table opens with.

/// The three-line heading every table opens with.
pub(crate) fn Fn(Title:&str) {
	println!("========================================");

	println!("{}", Title);

	println!("========================================");
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Configuration,
	Script::Contract::Action,
};
