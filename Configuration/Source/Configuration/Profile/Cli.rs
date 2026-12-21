//! # Configuration::Profile::Cli: the profile name and override helpers Build and Run share
//!
//! ## Contract
//!
//! - `Alias(Name, Config) -> String`: resolve a profile alias from
//!   `Config.CLI.ProfileAliases`, or return `Name` unchanged.
//! - `Overrides(Environment, Workbench, NodeVersion, EnvironmentName,
//!   Dependency) -> HashMap<String, String>`: apply explicit flag overrides on
//!   top of a resolved environment; a workbench clears the other workbench
//!   flags and `BrowserProxy` before setting the chosen one.
//! - `MUST` the CLI override win over every other environment layer.
//!
//! ## Limits
//!
//! - Does not merge template, shell or profile values; `Build::CLI::Dual` and
//!   `Run::CLI::Dual` own those layers.
//! - Does not validate the workbench name against the configuration.
//!
//! Because: the build and run CLIs each carried the same alias and override
//! helpers; one owner keeps their resolution from drifting apart.

use std::collections::HashMap;

/// Resolve a profile name, following an alias when the file has one.
pub fn Alias(Name:&str, Config:&crate::Configuration::Struct) -> String {
	match &Config.CLI {
		Some(Settings) => {
			match Settings.ProfileAliases.get(Name) {
				Some(Resolved) => {
					return Resolved.clone();
				},

				None => {},
			}
		},

		None => {},
	}

	Name.to_string()
}

/// Apply the explicit flag overrides to a resolved environment.
pub fn Overrides(
	mut Environment:HashMap<String, String>,

	Workbench:&Option<String>,

	NodeVersion:&Option<String>,

	EnvironmentName:&Option<String>,

	Dependency:&Option<String>,
) -> HashMap<String, String> {
	match Workbench {
		Some(Chosen) => {
			// Clear every workbench flag, then set the chosen one.
			for Name in crate::Run::Environment::Workbench::Names {
				Environment.remove(*Name);
			}

			Environment.remove("BrowserProxy");

			Environment.insert(Chosen.clone(), "true".to_string());
		},

		None => {},
	}

	match NodeVersion {
		Some(Version) => {
			Environment.insert("NODE_VERSION".to_string(), Version.clone());
		},

		None => {},
	}

	match EnvironmentName {
		Some(Value) => {
			Environment.insert("NODE_ENV".to_string(), Value.clone());
		},

		None => {},
	}

	match Dependency {
		Some(Value) => {
			Environment.insert("Dependency".to_string(), Value.clone());
		},

		None => {},
	}

	Environment
}
