//! # Test::Identity::Query::Support::Record: The record this checkout produces.

/// The record this checkout produces.
pub(crate) fn Fn() -> Identity::Struct {
	let Package =
		std::env::current_dir().expect("the test has a working directory");

	let Inventory = Identity::Inventory::Read::Fn(&Package)
		.expect("the inventory reads this package");

	Capture::Fn(&Inventory, Environment)
		.expect("the capture reads this package")
		.0
}

use ::Query::Setter;
use ::Query::{Build, Input};
use LibraryMaintain::Identity::{Capture, Fingerprint};
use Store::Inventory::Query::Database;
