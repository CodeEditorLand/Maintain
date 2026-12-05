
//! # Configuration::Profile::All: every profile name
//!
//! ## What this is
//!
//! The names of every profile the configuration declares, sorted.
//!
//! ## Why it exists
//!
//! The listing verb needs the names in one stable order, so the sort lives
//! here instead of in each printer.
//!
//! ## What it refuses
//!
//! - An unsorted answer: the order is the output contract.
//! - A copy: the names borrow from the configuration.
//! - A filter: a hidden profile is not a profile.

use crate::Configuration::Struct;

/// List every profile name, sorted.
pub fn Fn(Config:&Struct) -> Vec<&str> {
	let mut Profiles:Vec<&str> =
		Config.Profiles.keys().map(|Name| Name.as_str()).collect();

	Profiles.sort();

	Profiles
}
