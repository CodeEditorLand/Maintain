//! # Configuration::Profile: one build or run profile
//!
//! ## What this is
//!
//! A named set of build decisions: the description, the workbench, the
//! environment variables, the feature flags, and the optional Rhai script.
//!
//! ## Why it exists
//!
//! A profile is the unit a maintainer names on the command line, so it must
//! carry everything the build needs and nothing the build derives. Its
//! relations are the queries over a profile and its collection.
//!
//! ## What it refuses
//!
//! - A build command: the command is derived from the profile kind, not stored
//!   per profile.
//! - A derived key: every field pins the shipped spelling, including
//!   `rhai_script`.
//! - A second alias table: aliases live in `Configuration::CLI`.

use std::collections::HashMap;

use serde::Deserialize;

pub mod All;

pub mod Environment;

pub mod Features;

pub mod Get;

/// One build or run profile.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The prose that describes the profile.
	#[serde(rename = "description")]
	pub Description:Option<String>,

	/// The workbench type the profile builds.
	#[serde(rename = "workbench")]
	pub Workbench:Option<String>,

	/// The environment variables the profile sets.
	#[serde(rename = "env")]
	pub Environment:Option<HashMap<String, String>>,

	/// The feature flags the profile turns on or off.
	#[serde(rename = "features")]
	pub Features:Option<HashMap<String, bool>>,

	/// The Rhai script the profile runs before the build.
	#[serde(rename = "rhai_script")]
	pub RhaiScript:Option<String>,
}
