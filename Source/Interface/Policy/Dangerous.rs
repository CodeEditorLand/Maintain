//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Policy/Dangerous.rs
//=============================================================================//
// Module: Dangerous
//
// Brief Description: Which writes Land refuses unless the policy allows them.
//
// WHY THIS EXISTS:
// ================
//
// Most of Land's tree is ours to update. Two regions are not: the vendored
// fork roots, whose patches an upstream bump can break, and the dependents
// of anything inside them. This type states that boundary once, so a verb
// asks the policy before writing instead of deciding per verb what is safe.
//
// WHAT IT REFUSES:
// ================
//
// - An implicit yes: `Dependents` is false unless the file says otherwise,
//   so reaching outside the boundary is always a written decision.
// - A path pattern: the allow and repo lists are directory names relative
//   to the Land root, not globs a verb has to interpret.
//=============================================================================//

use serde::{Deserialize, Serialize};

/// Which writes Land refuses unless the policy allows them.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dangerous {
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
