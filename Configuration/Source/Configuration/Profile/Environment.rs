//! # Configuration::Profile::Environment: the environment a profile resolves to
//!
//! ## What this is
//!
//! The template values, overridden by the profile's own variables, plus the
//! workbench variable set to `true`.
//!
//! ## Why it exists
//!
//! Two callers need the same answer - the build that prints it and the run
//! that starts a child with it - so the layering is decided once instead of
//! per verb.
//!
//! ## What it refuses
//!
//! - A shell read: merging the process environment is the caller's step.
//! - A feature flag: flags become variables through
//!   `Configuration::Feature::Environment`.
//! - A second template site: the template block is the only starting point.

use std::collections::HashMap;

use crate::Configuration::Struct;

/// Resolve the environment variables one profile contributes.
pub fn Fn(Config:&Struct, Name:&str) -> HashMap<String, String> {
	let mut Vars:HashMap<String, String> = HashMap::new();

	match &Config.Templates {
		Some(Templates) => {
			for (Key, Value) in &Templates.Environment {
				Vars.insert(Key.clone(), Value.clone());
			}
		},

		None => {},
	}

	match Config.Profiles.get(Name) {
		Some(Found) => {
			match &Found.Environment {
				Some(Values) => {
					for (Key, Value) in Values {
						Vars.insert(Key.clone(), Value.clone());
					}
				},

				None => {},
			}
		},

		None => {},
	}

	let Workbench = crate::Configuration::Workbench::Default::Fn(Config, Name);

	Vars.insert(Workbench, "true".to_string());

	Vars
}
