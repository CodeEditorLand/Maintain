//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Policy/Python.rs
//=============================================================================//
// Module: Python
//
// Brief Description: How Python requirements are treated.
//
// WHY THIS EXISTS:
// ================
//
// Python is the one ecosystem in Land with no lockfile, so a write cannot
// be proven by resolution. This type states the manager that owns the
// requirements and the packages the pass leaves alone, which is what lets
// a verb report instead of guess when no manager is named.
//
// WHAT IT REFUSES:
// ================
//
// - An invented manager: `none` is a real value and means the pass is
//   report-only.
// - A write without a manager: a verb must check this field before it
//   touches `requirements.txt`.
// - A silent skip: `Reject` names a package the pass must leave alone.
//=============================================================================//

use serde::{Deserialize, Serialize};

/// How Python requirements are treated.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Python {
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
