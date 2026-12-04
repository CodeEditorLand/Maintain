//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Policy/Npm.rs
//=============================================================================//
// Module: Npm
//
// Brief Description: How npm versions are written and which are refused.
//
// WHY THIS EXISTS:
// ================
//
// A `package.json` carries five dependency blocks, and a pass that reads
// only `dependencies` leaves the rest behind. This type names every block
// the pass visits, how many lookups may run at once, and what a lookup
// asks for, so the npm half of a pass is decided by the file and not by
// the verb that runs it.
//
// WHAT IT REFUSES:
// ================
//
// - A guessed block: `DepGroups` is the complete list, and a block outside
//   it is not read.
// - Unbounded work: `Concurrency` is always a number, never "as many as
//   possible".
// - A silent skip: `Reject` names a package the pass must leave alone.
//=============================================================================//

use serde::{Deserialize, Serialize};

/// How npm versions are written and which are refused.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Npm {
	/// The dependency blocks of a `package.json` the pass visits.
	#[serde(default)]
	pub DepGroups:Vec<String>,

	/// How many registry lookups may run at the same time.
	#[serde(default)]
	pub Concurrency:u32,

	/// What a lookup asks for, such as `latest`.
	#[serde(default)]
	pub Target:String,

	/// Packages the pass must leave at their current version.
	#[serde(default)]
	pub Reject:Vec<String>,

	/// Packages the pass may move even when another rule refuses them.
	#[serde(default)]
	pub Allow:Vec<String>,
}
