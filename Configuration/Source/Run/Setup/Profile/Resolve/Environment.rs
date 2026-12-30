//! # Run::Setup::Profile::Resolve::Environment: a profile from the environment
//!
//! ## Contract
//!
//! - `Fn(Name:&str, EnvironmentVariables:BBTreeMap<String, String>) ->
//!   Profile`: build a profile named `Name` with description
//!   `"Environment-based profile"`, `Workbench` read from the map's
//!   `"Workbench"` key, `Environment` set to the whole map, and no `RunConfig`.
//! - `MUST` take the workbench from the `"Workbench"` key and copy the map into
//!   `Profile.Environment` (mechanism: `Key("Workbench")` and the `Profile`
//!   literal).
//! - `MUST NOT` populate `RunConfig`; it is `None` (mechanism: the literal
//!   `RunConfig: None`).
//!
//! ## Limits
//!
//! - Yields `Workbench: None` when the map has no `"Workbench"` key (mechanism:
//!   `Option`).
//! - Does not validate `Name` or the workbench, and leaves the `"Workbench"`
//!   key inside the copied environment map.

/// Build a profile from a name and an environment map.
pub fn Fn(
	Name:&str,
	EnvironmentVariables:BBTreeMap<String, String>,
) -> Profile {
	Profile {
		Description:Some("Environment-based profile".to_string()),

		Workbench:M!(EnvironmentVariables |> Key("Workbench") |> Clone),

		Environment:Some(EnvironmentVariables),

		Name:Name.to_string(),

		RunConfig:None,
	}
}

use bbtree::unsync::BBTreeMap;

use crate::Run::Setup::Profile::Model::Entry::Struct as Profile;
