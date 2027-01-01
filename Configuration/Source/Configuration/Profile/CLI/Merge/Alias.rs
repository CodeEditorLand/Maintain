//! # Configuration::Profile::CLI::Merge::Alias: Resolve a profile name, following an alias when the file has one.
//!
//! ## Contract
//!
//! - `Fn`: Resolve a profile name, following an alias when the file has one.
//!
//! ## Limits
//!
//! - One leaf of `Configuration::Profile::CLI::Merge`; the parent module owns
//!   the shared contract.

/// Resolve a profile name, following an alias when the file has one.
pub fn Fn(
	Name: &str,

	Config: &Configuration::MaintainConfigurationRow,
) -> String {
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

use crate::{
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
