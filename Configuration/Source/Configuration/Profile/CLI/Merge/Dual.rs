//! # Configuration::Profile::CLI::Merge::Dual: Merge the environment with the dual-path rule.
//!
//! ## Contract
//!
//! - `Fn`: Merge the environment with the dual-path rule.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Merge`; the parent module owns
//!   the shared contract.

/// Merge the environment with the dual-path rule.
pub fn Fn(
	Entry:&Profile,

	Config:&Configuration::Struct,

	MergeEnvironment:bool,

	Overrides:&[(String, String)],

	Relevant:fn(&str) -> bool,
) -> HashMap<String, String> {
	let mut Environment = HashMap::new();

	// Layer 1: the template defaults are the lowest priority.
	match &Config.Templates {
		Some(Templates) => {
			for (Key, Value) in &Templates.Environment {
				Environment.insert(Key.clone(), Value.clone());
			}
		},

		None => {},
	}

	// Layer 2: merge the shell environment, when it was asked for.
	match MergeEnvironment {
		true => {
			for (Key, Value) in Hosted::Environment::Read::Vars() {
				match Relevant(&Key) {
					true => {
						Environment.insert(Key, Value);
					},

					false => {},
				}
			}
		},

		false => {},
	}

	// Layer 3: the profile environment overrides the shell.
	match &Entry.Environment {
		Some(ProfileEnvironment) => {
			for (Key, Value) in ProfileEnvironment {
				Environment.insert(Key.clone(), Value.clone());
			}
		},

		None => {},
	}

	// Layer 4: the CLI overrides are the highest priority.
	for (Key, Value) in Overrides {
		Environment.insert(Key.clone(), Value.clone());
	}

	Environment
}

use std::collections::HashMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Configuration,
	Configuration::Profile::Struct as Profile,
};
