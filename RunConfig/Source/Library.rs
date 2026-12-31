//! # RunConfig: the resolved run configuration
//!
//! ## Contract
//!
//! - `New(Argument:&Argument, EnvironmentVariables:BBTreeMap<String, String>)
//!   -> Self`: build one configuration from the argument switches and a
//!   resolved environment.
//! - `IsDebug(&self) -> bool`: true only when the debug variable equals
//!   `"true"`.
//! - `Selected(&self) -> Option<String>`: the explicit `Workbench`, otherwise
//!   the first enabled name in `Workbench::Names::Const` order.
//! - `MUST` pin every serialized field spelling with `#[serde(rename = ...)]`.
//!
//! ## Limits
//!
//! - Does not apply defaults or merge environment layers; those live in
//!   `RunFallback` and `RunResolve`.
//! - Does not validate the resolved configuration.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// The resolved configuration of one development run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunConfiguration {
	/// The profile name this run resolved.
	#[serde(rename = "profile_name")]
	pub ProfileName: String,

	/// The workbench the flags selected.
	#[serde(rename = "workbench")]
	pub Workbench: Option<String>,

	/// The environment the run resolved.
	#[serde(rename = "env_vars")]
	pub EnvironmentVariables: BBTreeMap<String, String>,

	/// Whether hot reload is enabled.
	#[serde(rename = "hot_reload")]
	pub HotReload: bool,

	/// Whether watch mode is enabled.
	#[serde(rename = "watch")]
	pub Watch: bool,

	/// The port the live-reload client connects to.
	#[serde(rename = "live_reload_port")]
	pub LiveReloadPort: u16,

	/// The command to execute.
	#[serde(rename = "command")]
	pub Command: Vec<String>,

	/// The directory the command runs in.
	#[serde(rename = "working_dir")]
	pub WorkingDir: PathBuf,
}

pub mod IsDebug;

pub mod New;

pub mod Selected;

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
