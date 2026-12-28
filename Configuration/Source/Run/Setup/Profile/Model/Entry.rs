//! # Run::Setup::Profile::Model::Entry: one run profile
//!
//! ## Contract
//!
//! - `Struct`: one run profile with `Name`, `Description`, `Workbench`,
//!   `Environment` and optional `RunConfig`, serialized as `name`,
//!   `description`, `workbench`, `env` and `run_config`.
//! - `MUST` pin every serialized key with `#[serde(rename = ...)]`.
//! - `MUST` require `Name`: `name` has no default (mechanism: serde requires
//!   the field).
//! - `MUST NOT` require `Description`, `Workbench`, `Environment` or
//!   `RunConfig`; each defaults to `None` (mechanism: `#[serde(default)]` on
//!   `Option`).
//!
//! ## Limits
//!
//! - Does not validate the profile; `Run::Setup::Profile::Apply::Validate` owns
//!   the warnings and issues.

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

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Run::Setup::Profile::Model::Config::Struct as RunProfileConfig;
