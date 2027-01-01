//! # RunProfileModel::Entry: one run profile
//!
//! ## Contract
//!
//! - `RunProfileModelEntryRow`: one run profile with `Name`, `Description`, `Workbench`,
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
//! - Does not validate the profile; `RunProfile::Apply::Validate` owns the
//!   warnings and issues.

/// One run profile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunProfileModelEntryRow {

	/// The name the profile is looked up by.
	#[serde(rename = "name")]
	pub Name: String,

	/// The prose that describes the profile.
	#[serde(rename = "description", default)]
	pub Description: Option<String>,

	/// The workbench type the profile runs.
	#[serde(rename = "workbench", default)]
	pub Workbench: Option<String>,

	/// The environment variables the profile sets.
	#[serde(rename = "env", default)]
	pub Environment: Option<BBTreeMap<String, String>>,

	/// The run settings the profile overrides.
	#[serde(rename = "run_config", default)]
	pub RunConfig: Option<RunProfileConfig>,
}

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};

use crate::Config::RunProfileModelConfiguration as RunProfileConfig;
