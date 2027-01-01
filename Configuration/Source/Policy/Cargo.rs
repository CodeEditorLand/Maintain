//! # Policy::Cargo: how Cargo versions are written
//!
//! ## Contract
//!
//! - `PolicyCargo`: the requirement spelling a Cargo write uses, the bounds it
//!   may cross, and the crates it leaves alone.
//! - `MUST` keep one spelling: `PinStyle` is the only pin style; `exact` writes
//!   `=<Version>` and any other value writes a bare version.
//! - `Reject` names crates a pass must leave alone; `Allow` names crates it may
//!   move even when `Reject` names them (mechanism:
//!   `Update::Planning::Refuse::Fn` checks `Allow` first).
//! - `Incompatible` and `IgnoreRustVersion` reach `cargo upgrade` as
//!   `--incompatible` and `--ignore-rust-version`; `Reject` reaches it as one
//!   `--exclude` pair per crate (mechanism:
//!   `Update::Planning::Plan::Run::Build::Fn`).
//!
//! ## Limits
//!
//! - Does not name a toolchain or a resolved version: `IgnoreRustVersion` only
//!   says whether a pass may cross the manifest's `rust-version`.
//! - `ExpandVersions` applies only in `Mode::Latest` and only to a crate
//!   outside `Registry::Chain`.
//!
//! Because: a requirement can be written many ways, and one fixed spelling
//! keeps two passes from producing a diff on every run.

/// How Cargo versions are written and which are refused.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Cargo")]
#[serde(rename_all = "camelCase")]
pub struct PolicyCargo {
	/// Whether a pass may move across an incompatible version bound.
	#[serde(default)]
	pub Incompatible: bool,

	/// Whether a pass may move past the manifest's `rust-version`.
	#[serde(default)]
	pub IgnoreRustVersion: bool,

	/// Whether a requirement is widened to the locked version before it is
	/// rewritten.
	#[serde(default)]
	pub ExpandVersions: bool,

	/// The requirement spelling a write uses; `exact` writes `=<Version>`.
	#[serde(default)]
	pub PinStyle: String,

	/// Crates the pass must leave at their current version.
	#[serde(default)]
	pub Reject: Vec<String>,

	/// Crates the pass may move even when another rule refuses them.
	#[serde(default)]
	pub Allow: Vec<String>,
}

use serde::{Deserialize, Serialize};
