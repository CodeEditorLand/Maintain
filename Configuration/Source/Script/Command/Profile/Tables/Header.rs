//! # Script::Command::Profile::Tables::Header: The three-line heading every table opens with.

/// The three-line heading every table opens with.
pub(crate) fn Fn(Title:&str) {

	println!("========================================");

	println!("{}", Title);

	println!("========================================");
}

use std::path::Path;

use crate::{
	Configuration,
	Runtime::Error::{Enum, Result::Type},
	Script::Contract::Action,
};
