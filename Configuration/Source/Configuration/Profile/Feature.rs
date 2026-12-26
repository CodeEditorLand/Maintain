//! # Configuration::Profile::Feature: the feature flags a profile resolves to
//!
//! ## Contract
//!
//! - `Fn(Config, Name) -> HashMap<String, bool>`: every declared feature at its
//!   `Default` (or `false` when absent), overlaid by the profile's own
//!   `Features` values.
//! - `MUST` give every declared feature an answer (mechanism: the loop over
//!   `Config.Features` with `unwrap_or(false)`).
//!
//! ## Limits
//!
//! - Does not require a profile flag to be declared: a flag the profile names
//!   is inserted even when `Config.Features` omits it.
//! - Does not apply `DependsOn` or check that a dependency is enabled.
//! - Does not check that `Name` exists; an unknown name yields the declared
//!   defaults.

/// Resolve the feature flags one profile contributes.
pub fn Fn(Config:&Struct, Name:&str) -> HashMap<String, bool> {

	let mut Flags:HashMap<String, bool> = HashMap::new();

	match &Config.Features {
		Some(Declared) => {
			for (Key, Value) in Declared {
				Flags.insert(Key.clone(), Value.Default.unwrap_or(false));
			}
		},

		None => {},
	}

	match Config.Profiles.get(Name) {
		Some(Found) => {
			match &Found.Features {
				Some(Values) => {
					for (Key, Value) in Values {
						Flags.insert(Key.clone(), *Value);
					}
				},

				None => {},
			}
		},

		None => {},
	}

	Flags
}

use std::collections::HashMap;

use crate::Configuration::Struct;
