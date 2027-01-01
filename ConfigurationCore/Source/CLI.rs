//! # ConfigurationCore::CLI: the CLI settings of the configuration file
//!
//! ## Contract
//!
//! - `ConfigurationCoreCLI`: the CLI settings: `DefaultProfile`, `ConfigFile`, `LogFormat`,
//!   `Colors`, `Progress`, `DryRunDefault` and the `ProfileAliases` map, all
//!   optional except `ProfileAliases`.
//! - `MUST` pin the serde keys to the shipped spellings `default_profile`,
//!   `config_file`, `log_format`, `colors`, `progress`, `dry_run_default` and
//!   `profile_aliases` (mechanism: `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not resolve an alias: `ProfileAliases` is the table a caller reads.
//! - Does not apply any setting; the build and run CLI read `DefaultProfile`
//!   and `ProfileAliases`, and the remaining fields have no reader here.
//! - Does not supply a default profile or default path: an absent field is
//!   `None`.

/// The CLI settings of the configuration file.
#[derive(Debug, Deserialize, Clone)]
pub struct ConfigurationCoreCLI {

	/// The profile used when none is named.
	#[serde(rename = "default_profile")]
	pub DefaultProfile: Option<String>,

	/// The configuration file path the file declares.
	#[serde(rename = "config_file")]
	pub ConfigFile: Option<String>,

	/// The log format the file declares.
	#[serde(rename = "log_format")]
	pub LogFormat: Option<String>,

	/// Whether the output is coloured.
	#[serde(rename = "colors")]
	pub Colors: Option<bool>,

	/// Whether progress output is enabled.
	#[serde(rename = "progress")]
	pub Progress: Option<bool>,

	/// Whether a dry run is the default.
	#[serde(rename = "dry_run_default")]
	pub DryRunDefault: Option<bool>,

	/// The profile aliases, by the name a maintainer types.
	#[serde(rename = "profile_aliases")]
	pub ProfileAliases: BBTreeMap<String, String>,
}

// Canonical ConfigurationCoreConfigurationCoreCLI Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	ConfigurationCoreCLIKind,

	"ConfigurationCoreConfigurationCoreCLI",

	ConfigurationCoreCLI,

	Columns = [
		"DefaultProfile",

		"ConfigFile",

		"LogFormat",

		"Colors",

		"Progress",

		"DryRunDefault",

		"ProfileAliases"
	]
);

/// Canonical Container row for one ConfigurationCoreCLI.
pub type ConfigurationCoreCLIContainer = Carrier::Row<ConfigurationCoreCLIKind>;

impl ConfigurationCoreCLI {

	/// Wraps this ConfigurationCoreCLI row as one canonical Container row.
	pub fn As_Container(&self) -> ConfigurationCoreCLIContainer {
		ConfigurationCoreCLIContainer::From_Body(
			String::from("ConfigurationCoreConfigurationCoreCLI"),

			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;

use serde::Deserialize;
