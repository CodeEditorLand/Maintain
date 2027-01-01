//! # Configuration: the Land configuration file
//!
//! ## Contract
//!
//! - `MaintainConfigurationRow`: the typed `land-config.json` root: `Version`, `Workbench`,
//!   `Features`, `Binary`, `Profiles`, `Templates`, `EnvironmentPrefixes`,
//!   `BuildCommands`, `EnvironmentVariables` and `CLI`.
//! - `MUST` pin every serde key with an explicit `#[serde(rename = "...")]`
//!   (mechanism: per-field attributes).
//! - `Schema index`: declares `Build`, `Load`, `Profile` and `Workbench` beside
//!   `MaintainConfigurationRow`; the schema-only sections `Binary`, `CLI`, `Environment`,
//!   `Feature`, `Output::Format`, `Parse` and `Template` live in the
//!   `ConfigurationCore` leaf crate and are reached through
//!   `::ConfigurationCore::<Module>`.
//!
//! ## Limits
//!
//! - Does not load or parse the file; `Configuration::Load` owns the JSON5
//!   reader (comments included).
//! - Does not supply defaults for absent keys; optional sections are `Option`
//!   and the loader decides.
//! - Derives `Deserialize` only, not `Serialize`.
//!
//! Because: every build and development run reads the same file, and one
//! root type plus one relation per section gives the file one spelling.

pub mod Build;

pub mod Load;

pub mod Profile;

pub mod Workbench;

/// The configuration loaded from `land-config.json`.
#[derive(Debug, Deserialize, Clone)]
pub struct MaintainConfigurationRow {

	/// The configuration format version.
	#[serde(rename = "version")]
	pub Version: String,

	/// The workbench settings.
	#[serde(rename = "workbench")]
	pub Workbench: Option<Workbench::ConfigurationWorkbench>,

	/// The feature flags.
	#[serde(rename = "features")]
	pub Features: Option<
		BBTreeMap<
			String,

			::ConfigurationCore::Feature::ConfigurationCoreFeature,

		>,

	>,

	/// The binary and signing settings.
	#[serde(rename = "binary")]
	pub Binary: Option<::ConfigurationCore::Binary::ConfigurationCoreBinary>,

	/// The build and run profiles, by name.
	#[serde(rename = "profiles")]
	pub Profiles: BBTreeMap<String, Profile::ConfigurationProfileRow>,

	/// The template values every profile starts from.
	#[serde(rename = "templates")]
	pub Templates:
		Option<::ConfigurationCore::Template::ConfigurationCoreTemplate>,

	/// The environment variable prefix of each crate.
	#[serde(rename = "env_prefixes")]
	pub EnvironmentPrefixes: Option<BBTreeMap<String, String>>,

	/// The build command templates, by profile kind.
	#[serde(rename = "build_commands")]
	pub BuildCommands: Option<BBTreeMap<String, String>>,

	/// The inventory of every environment variable the build knows.
	#[serde(rename = "environment_variables")]
	pub EnvironmentVariables: Option<
		::ConfigurationCore::Environment::Inventory::EnvironmentInventory,

	>,

	/// The CLI settings.
	#[serde(rename = "cli")]
	pub CLI: Option<::ConfigurationCore::CLI::ConfigurationCoreCLI>,
}

use bbtree::unsync::BBTreeMap;

use serde::Deserialize;
