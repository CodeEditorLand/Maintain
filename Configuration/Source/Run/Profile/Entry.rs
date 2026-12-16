//! # Run::Profile::Entry: one run profile
//!
//! ## What this is
//!
//! A named run profile as the configuration declares it: the name, the
//! description, the workbench, the environment, and the optional run
//! settings.
//!
//! ## What it refuses
//!
//! - A derived key: every field pins the shipped spelling, including
//!   `run_config`.
//! - A default in the type: an absent key is the loader's problem.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Run::Profile::Config::Struct as RunProfileConfig;

/// One run profile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// The name the profile is looked up by.
	#[serde(rename = "name")]
	pub Name:String,

	/// The prose that describes the profile.
	#[serde(rename = "description", default)]
	pub Description:Option<String>,

	/// The workbench type the profile runs.
	#[serde(rename = "workbench", default)]
	pub Workbench:Option<String>,

	/// The environment variables the profile sets.
	#[serde(rename = "env", default)]
	pub Environment:Option<HashMap<String, String>>,

	/// The run settings the profile overrides.
	#[serde(rename = "run_config", default)]
	pub RunConfig:Option<RunProfileConfig>,
}
