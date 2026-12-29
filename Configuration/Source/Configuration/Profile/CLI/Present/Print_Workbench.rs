//! # Configuration::Profile::CLI::Present::Print_Workbench: Print the feature set of one workbench.
//!
//! ## Contract
//!
//! - `Fn`: Print the feature set of one workbench.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Present`; the parent module owns
//!   the shared contract.

/// Print the feature set of one workbench.
pub fn Fn(Found:&crate::Configuration::Workbench::Feature::Struct) {
	match &Found.Coverage {
		Some(Coverage) => {
			println!("  Coverage: {}", Coverage);
		},

		None => {},
	}

	match &Found.Complexity {
		Some(Complexity) => {
			println!("  Complexity: {}", Complexity);
		},

		None => {},
	}

	match Found.Polyfills.unwrap_or(false) {
		true => {
			println!("  Polyfills: enabled");
		},

		false => {},
	}

	match Found.MountainProviders.unwrap_or(false) {
		true => {
			println!("  Mountain Providers: enabled");
		},

		false => {},
	}

	match Found.WindServices.unwrap_or(false) {
		true => {
			println!("  Wind Services: enabled");
		},

		false => {},
	}
}

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Configuration,
	Configuration::Profile::Struct as Profile,
};
