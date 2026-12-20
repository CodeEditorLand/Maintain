//! # Configuration::Profile::Environment: the environment a profile resolves to
//!
//! ## Contract
//!
//! - `Fn(Config, Name) -> HashMap<String, String>`: the template environment
//!   values, overlaid by the profile's own `Environment` values, plus the
//!   workbench name returned by `Workbench::Default::Fn` mapped to `true`.
//! - `MUST` let the profile's value win over a template value for the same key
//!   (mechanism: `HashMap::insert` after the template loop).
//!
//! ## Limits
//!
//! - Does not read the process environment; merging it is the caller's step.
//! - Does not include feature flags; `Configuration::Feature::Fn` turns those
//!   into variables.
//! - Does not expand shell syntax or resolve a template reference.
//! - Does not check that `Name` exists; an unknown name yields the template
//!   values plus the default workbench variable.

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
