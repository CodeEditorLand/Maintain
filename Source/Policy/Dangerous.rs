//! # Policy::Dangerous: which writes Land refuses
//!
//! ## What this is
//!
//! The boundary around the parts of the tree Land does not own: the
//! vendored fork roots and the dependents of anything inside them.
//!
//! ## Why it exists
//!
//! Most of Land's tree is ours to update. Two regions are not, because an
//! upstream bump can break a patch. Stating the boundary once means a verb
//! asks the policy before writing instead of deciding per verb what is safe.
//!
//! ## What it refuses
//!
//! - An implicit yes: `Dependents` is false unless the file says otherwise.
//! - A path pattern: the allow and repo lists are directory names relative to
//!   the Land root, not globs a verb has to interpret.

use serde::{Deserialize, Serialize};

/// Which writes Land refuses unless the policy allows them.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Dangerous")]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Whether a write may touch a dependent of a protected root.
	#[serde(default)]
	pub Dependents:bool,

	/// Protected directories a write may still enter.
	#[serde(default)]
	pub Allow:Vec<String>,

	/// Vendored fork roots a write may enter when `Dependents` is true.
	#[serde(default)]
	pub Repos:Vec<String>,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment:Option<String>,
}
