//! # Policy::NPM: how npm versions are written
//!
//! ## Contract
//!
//! - `PolicyNPM`: every `package.json` dependency block a pass visits, how many
//!   registry lookups may run at once, what a lookup asks for, and the packages
//!   the pass leaves alone.
//! - `MUST` pass the policy to `ncu`: `DepGroups` as `--dep`, `Concurrency` as
//!   `--concurrency`, `Target` as `--target` and `Reject` as `--reject`
//!   (mechanism: `Update::Planning::Plan::Run::Build::Plan::Ncu::Fn`).
//! - `Reject` names packages a pass must leave alone; `Allow` names packages it
//!   may move even when `Reject` names them (mechanism:
//!   `Update::Planning::Refuse::Fn` checks `Allow` first).
//! - `Concurrency` is a `u32`, so unbounded work is not expressible (mechanism:
//!   type).
//!
//! ## Limits
//!
//! - Does not write `package.json` itself: in `Mode::Latest` the `ncu` command
//!   moves the versions, and `Mode::Defined` leaves npm untouched.
//!
//! Because: a `package.json` carries five dependency blocks, and a pass that
//! reads only `dependencies` leaves the rest behind.

/// How npm versions are written and which are refused.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "NPM")]
#[serde(rename_all = "camelCase")]
pub struct PolicyNPM {
	/// The dependency blocks of a `package.json` the pass visits.
	#[serde(default)]
	pub DepGroups: Vec<String>,

	/// How many registry lookups may run at the same time.
	#[serde(default)]
	pub Concurrency: u32,

	/// What a lookup asks for, such as `latest`.
	#[serde(default)]
	pub Target: String,

	/// Packages the pass must leave at their current version.
	#[serde(default)]
	pub Reject: Vec<String>,

	/// Packages the pass may move even when another rule refuses them.
	#[serde(default)]
	pub Allow: Vec<String>,
}

use serde::{Deserialize, Serialize};
