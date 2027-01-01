//! # Configuration::Profile: one build or run profile
//!
//! ## Contract
//!
//! - `ConfigurationProfileRow`: one profile: `Description`, `Workbench`,
//!   `Environment` and `Features`, all optional.
//! - `MUST` pin the serde keys to the shipped spellings `description`,
//!   `workbench`, `env` and `features` (mechanism: `#[serde(rename = "...")]`).
//! - Declares the profile relations `All`, `CLI`, `Environment`, `Feature`,
//!   `Get` and `Kind` (profile-name classification).
//!
//! ## Limits
//!
//! - Does not store a build command: `Configuration::Build` reads
//!   `Configuration.BuildCommands`.
//! - Does not store aliases:
//!   `ConfigurationCore::CLI::ConfigurationCoreCLI::ProfileAliases` owns them.
//! - Does not supply defaults: an absent field deserialises to `None`.

pub mod All;

pub mod CLI;

pub mod Environment;

pub mod Feature;

pub mod Get;

pub mod Kind;

/// One build or run profile.
#[derive(Debug, Deserialize, Clone)]
pub struct ConfigurationProfileRow {
	/// The prose that describes the profile.
	#[serde(rename = "description")]
	pub Description: Option<String>,

	/// The workbench type the profile builds.
	#[serde(rename = "workbench")]
	pub Workbench: Option<String>,

	/// The environment variables the profile sets.
	#[serde(rename = "env")]
	pub Environment: Option<BBTreeMap<String, String>>,

	/// The feature flags the profile turns on or off.
	#[serde(rename = "features")]
	pub Features: Option<BBTreeMap<String, bool>>,
}

use bbtree::unsync::BBTreeMap;
use serde::Deserialize;
