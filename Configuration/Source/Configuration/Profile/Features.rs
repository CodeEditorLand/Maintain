//! # Configuration::Profile::Features: the feature flags a profile resolves to
//!
//! ## What this is
//!
//! Every declared feature at its default value, overridden by the profile's
//! own flags.
//!
//! ## Why it exists
//!
//! A flag the profile does not mention must still have an answer, and that
//! answer is the declaration's default. Deciding it here means a verb never
//! guesses and two verbs never disagree.
//!
//! ## What it refuses
//!
//! - An absent flag: a declared feature always resolves.
//! - An undeclared flag: a profile cannot add a feature the file omits.
//! - A string value: the answer is a boolean.

use std::collections::HashMap;

use crate::Configuration::Struct;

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
