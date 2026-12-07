//! # Policy::Python: how Python requirements are treated
//!
//! ## What this is
//!
//! The manager that owns `requirements.txt` and the packages a pass leaves
//! alone.
//!
//! ## Why it exists
//!
//! Python is the one ecosystem in Land with no lockfile, so a write cannot
//! be proven by resolution. Naming the manager and the exceptions lets a
//! verb report instead of guess when no manager is named.
//!
//! ## What it refuses
//!
//! - An invented manager: `none` is a real value and means the pass is
//!   report-only.
//! - A write without a manager: a verb must check this field before it touches
//!   `requirements.txt`.
//! - A silent skip: `Reject` names a package the pass must leave alone.

use serde::{Deserialize, Serialize};

/// How Python requirements are treated.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Python")]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The manager that owns the requirements, or `none` for report-only.
	#[serde(default)]
	pub Manager:String,

	/// Packages the pass must leave at their current version.
	#[serde(default)]
	pub Reject:Vec<String>,

	/// Packages the pass may move even when another rule refuses them.
	#[serde(default)]
	pub Allow:Vec<String>,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment:Option<String>,
}
