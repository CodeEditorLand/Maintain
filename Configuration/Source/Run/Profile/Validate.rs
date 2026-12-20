//! # Run::Profile::Validate: the profile validator
//!
//! ## Contract
//!
//! - `Fn(Profile:&Profile) -> (Vec<String>, Vec<String>)`: return the warning
//!   messages and the blocking issue messages for one profile.
//! - `MUST` report a missing description and an absent or empty environment as
//!   warnings, and a missing workbench and a declared zero `LiveReloadPort` as
//!   issues (mechanism: the `match` arms over the fields).
//! - `MUST` return both lists without printing them (mechanism: the tuple
//!   return; no `Report` call).
//! - `MUST NOT` merge warnings and issues into one list (mechanism: two
//!   separate `Vec<String>` values returned as a tuple).
//! - Refuses to check `LiveReloadPort` when `RunConfig` is `None`: only a
//!   declared block is checked (mechanism: `match &Profile.RunConfig` with a
//!   `None` arm).
//!
//! ## Limits
//!
//! - Does not check that `Workbench` names a known workbench, that
//!   `Environment` has required keys, or that `Profile.Name` is non-empty.
//! - Does not validate a defaulted `RunConfig`; an absent block produces no
//!   port issue.

use crate::Run::Profile::Entry::Struct as Profile;

/// Return the warnings and issues for one profile.
pub fn Fn(Profile:&Profile) -> (Vec<String>, Vec<String>) {

	let mut Warnings = Vec::new();

	let mut Issues = Vec::new();

	match Profile.Description.is_none() {
		true => {
			Warnings.push("Profile has no description".to_string());
		},

		false => {},
	}

	match Profile.Workbench.is_none() {
		true => {
			Issues.push("Profile has no workbench type specified".to_string());
		},

		false => {},
	}

	let NoEnvironment = match &Profile.Environment {
		Some(Declared) => Declared.is_empty(),

		None => true,
	};

	match NoEnvironment {
		true => {
			Warnings.push(
				"Profile has no environment variables defined".to_string(),
			);
		},

		false => {},
	}

	match &Profile.RunConfig {
		Some(Settings) => {
			match Settings.LiveReloadPort == 0 {
				true => {
					Issues.push("Live-reload port cannot be 0".to_string());
				},

				false => {},
			}
		},

		None => {},
	}

	(Warnings, Issues)
}
