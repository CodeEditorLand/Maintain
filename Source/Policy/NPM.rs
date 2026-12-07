//! # Policy::NPM: how npm versions are written
//!
//! ## What this is
//!
//! Every `package.json` dependency block a pass visits, how many registry
//! lookups may run at once, and the packages it must leave alone.
//!
//! ## Why it exists
//!
//! A `package.json` carries five dependency blocks, and a pass that reads
//! only `dependencies` leaves the rest behind. Naming every block here means
//! the npm half of a pass is decided by the file, not by the verb.
//!
//! ## What it refuses
//!
//! - A guessed block: `DepGroups` is the complete list, and a block outside it
//!   is not read.
//! - Unbounded work: `Concurrency` is always a number.
//! - A silent skip: `Reject` names a package the pass must leave alone.

use serde::{Deserialize, Serialize};

/// How npm versions are written and which are refused.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "NPM")]
#[serde(rename_all = "camelCase")]
pub struct Struct {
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
