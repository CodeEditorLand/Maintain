//! # Configuration::Profile::CLI::Present::Header: Print the header of one build or run.
//!
//! ## Contract
//!
//! - `Fn`: Print the header of one build or run.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Present`; the parent module owns
//!   the shared contract.

/// Print the header of one build or run.
pub fn Fn(Verb:&str, Name:&str, Entry:&Profile) {
	println!("\n========================================");

	println!("Land {Verb}: {Name}");

	println!("========================================");

	match &Entry.Description {
		Some(Description) => {
			println!("Description: {}", Description);
		},

		None => {},
	}

	match &Entry.Workbench {
		Some(Workbench) => {
			println!("Workbench: {}", Workbench);
		},

		None => {},
	}
}

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Configuration,
	Configuration::Profile::Struct as Profile,
};
