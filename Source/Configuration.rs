//! # Configuration: the Land configuration file
//!
//! ## What this is
//!
//! `land-config.json` as typed Rust: the profiles, the templates, the
//! workbench feature sets, the binary and signing settings, the environment
//! inventory, and the CLI settings. The file is JSON5, so it may carry
//! comments.
//!
//! ## Why it exists
//!
//! Every build and every development run reads the same file, and a second
//! reader with its own shape would drift from the first. One root type plus
//! one relation per section means the file has exactly one spelling in the
//! crate.
//!
//! ## What it refuses
//!
//! - A derived serialization key: every field pins the key the shipped file
//!   already uses, so a PascalCase identifier never renames the contract.
//! - A second loader: `Configuration::Load` is the only reader.
//! - A default in the type: an absent key is the loader's problem.

use std::collections::HashMap;

use serde::Deserialize;

pub mod Binary;

pub mod Build;

pub mod CLI;

pub mod Environment;

pub mod Feature;

pub mod Load;

pub mod Parse;

pub mod Profile;

pub mod Templates;

pub mod Workbench;

pub mod Output {

	pub mod Format;
}

/// The configuration loaded from `land-config.json`.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The configuration format version.
	#[serde(rename = "version")]
	pub Version:String,

	/// The workbench settings.
	#[serde(rename = "workbench")]
	pub Workbench:Option<Workbench::Struct>,

	/// The feature flags.
	#[serde(rename = "features")]
	pub Features:Option<HashMap<String, Feature::Struct>>,

	/// The binary and signing settings.
	#[serde(rename = "binary")]
	pub Binary:Option<Binary::Struct>,

	/// The build and run profiles, by name.
	#[serde(rename = "profiles")]
	pub Profiles:HashMap<String, Profile::Struct>,

	/// The template values every profile starts from.
	#[serde(rename = "templates")]
	pub Templates:Option<Templates::Struct>,

	/// The environment variable prefix of each crate.
	#[serde(rename = "env_prefixes")]
	pub EnvironmentPrefixes:Option<HashMap<String, String>>,

	/// The build command templates, by profile kind.
	#[serde(rename = "build_commands")]
	pub BuildCommands:Option<HashMap<String, String>>,

	/// The inventory of every environment variable the build knows.
	#[serde(rename = "environment_variables")]
	pub EnvironmentVariables:Option<Environment::Inventory::Struct>,

	/// The CLI settings.
	#[serde(rename = "cli")]
	pub CLI:Option<CLI::Struct>,
}
