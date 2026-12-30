//! # Configuration: the Land configuration file
//!
//! ## Contract
//!
//! - `Struct`: the typed `land-config.json` root: `Version`, `Workbench`,
//!   `Features`, `Binary`, `Profiles`, `Templates`, `EnvironmentPrefixes`,
//!   `BuildCommands`, `EnvironmentVariables` and `CLI`.
//! - `MUST` pin every serde key with an explicit `#[serde(rename = "...")]`
//!   (mechanism: per-field attributes).
//! - `Schema index`: declares `Binary`, `Build`, `CLI`, `Environment`,
//!   `Feature`, `Load`, `Parse`, `Profile`, `Template`, `Workbench` and the
//!   inline `Output::Format` beside `Struct`.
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

pub mod Binary;

pub mod Build;

pub mod CLI;

pub mod Environment;

pub mod Feature;

pub mod Load;

pub mod Parse;

pub mod Profile;

pub mod Template;

pub mod Workbench;

pub mod Output {
	//! # Configuration::Output: the output format declarations.

	/// The output format setting.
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
	pub Features:Option<BBTreeMap<String, Feature::Struct>>,

	/// The binary and signing settings.
	#[serde(rename = "binary")]
	pub Binary:Option<Binary::Struct>,

	/// The build and run profiles, by name.
	#[serde(rename = "profiles")]
	pub Profiles:BBTreeMap<String, Profile::Struct>,

	/// The template values every profile starts from.
	#[serde(rename = "templates")]
	pub Templates:Option<Template::Struct>,

	/// The environment variable prefix of each crate.
	#[serde(rename = "env_prefixes")]
	pub EnvironmentPrefixes:Option<BBTreeMap<String, String>>,

	/// The build command templates, by profile kind.
	#[serde(rename = "build_commands")]
	pub BuildCommands:Option<BBTreeMap<String, String>>,

	/// The inventory of every environment variable the build knows.
	#[serde(rename = "environment_variables")]
	pub EnvironmentVariables:Option<Environment::Inventory::Struct>,

	/// The CLI settings.
	#[serde(rename = "cli")]
	pub CLI:Option<CLI::Struct>,
}

use bbtree::unsync::BBTreeMap;
use serde::Deserialize;
