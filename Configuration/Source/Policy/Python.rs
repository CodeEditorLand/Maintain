//! # Policy::Python: how Python requirements are treated
//!
//! ## Contract
//!
//! - `PolicyPython`: the manager that owns `requirements.txt` and the packages
//!   a pass leaves alone.
//! - `Manager` MUST be `uv` for a write: only `uv` runs `uv lock --upgrade`;
//!   every other value, `none` included, is report-only (mechanism:
//!   `Update::Planning::Plan::Run::Build::Manifest::Ecosystem::Python::Fn`
//!   checks `Manager == "uv"`).
//! - `Reject` names packages a pass must leave alone; `Allow` names packages it
//!   may move even when `Reject` names them (mechanism:
//!   `Update::Planning::Refuse::Fn` checks `Allow` first).
//!
//! ## Limits
//!
//! - Does not resolve or rewrite `requirements.txt`: Python has no lockfile, so
//!   a write cannot be proven by resolution and the pass reports.
//!
//! Because: Python is the one ecosystem in Land with no lockfile, so naming
//! the manager lets a verb report instead of guess.

/// How Python requirements are treated.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Python")]
#[serde(rename_all = "camelCase")]
pub struct PolicyPython {
	/// The manager that owns the requirements; `uv` writes, any other value
	/// is report-only.
	#[serde(default)]
	pub Manager: String,

	/// Packages the pass must leave at their current version.
	#[serde(default)]
	pub Reject: Vec<String>,

	/// Packages the pass may move even when another rule refuses them.
	#[serde(default)]
	pub Allow: Vec<String>,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment: Option<String>,
}

use serde::{Deserialize, Serialize};
