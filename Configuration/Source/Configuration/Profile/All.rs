//! # Configuration::Profile::All: every profile name
//!
//! ## Contract
//!
//! - `Fn(Config) -> Vec<&str>`: every key of `Config.Profiles`, sorted.
//! - `MUST` return the names sorted (mechanism: `Vec::sort`).
//!
//! ## Limits
//!
//! - Does not filter: every declared profile is returned.
//! - Borrows the names from `Config`; it does not copy them.
//! - Does not resolve aliases: `ConfigurationCore::CLI` owns them.

/// List every profile name, sorted.
pub fn Fn(Config: &MaintainConfigurationRow) -> Vec<&str> {
	let mut Profiles: Vec<&str> =
		Config.Profiles.keys().map(|Name| Name.as_str()).collect();

	Profiles.sort();

	Profiles
}

use crate::Configuration::MaintainConfigurationRow;
