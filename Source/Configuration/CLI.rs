
//! # Configuration::CLI: the CLI settings of the configuration file
//!
//! ## What this is
//!
//! The default profile, the configuration file path, the log format, the
//! colour and progress switches, the dry-run default, and the profile
//! aliases.
//!
//! ## Why it exists
//!
//! An alias such as `debug-mountain` is a shortcut a maintainer types, so it
//! belongs to the file rather than to the parser. Reading it here means the
//! build and the run resolve the same alias the same way.
//!
//! ## What it refuses
//!
//! - A hardcoded alias: the file names them.
//! - A derived key: every field pins the shipped spelling, including
//!   `default_profile` and `profile_aliases`.
//! - A second default: `DryRunDefault` is a value the verb reads.

use std::collections::HashMap;

use serde::Deserialize;

/// The CLI settings of the configuration file.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The profile used when none is named.
	#[serde(rename = "default_profile")]
	pub DefaultProfile:Option<String>,

	/// The configuration file path the CLI reads.
	#[serde(rename = "config_file")]
	pub ConfigFile:Option<String>,

	/// The log format the build prints.
	#[serde(rename = "log_format")]
	pub LogFormat:Option<String>,

	/// Whether the output is coloured.
	#[serde(rename = "colors")]
	pub Colors:Option<bool>,

	/// Whether the build prints progress.
	#[serde(rename = "progress")]
	pub Progress:Option<bool>,

	/// Whether a dry run is the default.
	#[serde(rename = "dry_run_default")]
	pub DryRunDefault:Option<bool>,

	/// The profile aliases, by the name a maintainer types.
	#[serde(rename = "profile_aliases")]
	pub ProfileAliases:HashMap<String, String>,
}
