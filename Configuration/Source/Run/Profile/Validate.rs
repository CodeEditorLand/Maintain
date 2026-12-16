//! # Run::Profile::Validate: the profile validator
//!
//! ## What this is
//!
//! The two lists a profile produces: the warnings that do not stop a run and
//! the issues that do.
//!
//! ## What it refuses
//!
//! - A printed result: the caller owns the output.
//! - A merged list: a warning and an issue are different answers.

use crate::Run::Profile::Entry::Struct as Profile;

/// Validate one profile, returning its warnings and its issues.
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
