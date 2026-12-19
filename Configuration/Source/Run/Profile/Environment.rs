//! # Run::Profile::Environment: a profile from the environment
//!
//! ## What this is
//!
//! The one constructor of a profile that is not declared in a file: the
//! name, a fixed description, the workbench the environment names, and the
//! environment itself.
//!
//! ## What it refuses
//!
//! - A renamed workbench: the lookup is `Workbench`.
//! - A hidden description: the profile says where it came from.

use std::collections::HashMap;

use crate::Run::Profile::Entry::Struct as Profile;

/// Build a profile from an environment map.
pub fn Fn(Name:&str, EnvironmentVariables:HashMap<String, String>) -> Profile {
	Profile {
		Description:Some("Environment-based profile".to_string()),

		Environment:Some(EnvironmentVariables),

		Name:Name.to_string(),

		RunConfig:None,

		Workbench:M!(EnvironmentVariables |> Key("Workbench") |> Clone),
	}
}
