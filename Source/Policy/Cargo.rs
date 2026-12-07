//! # Policy::Cargo: how Cargo versions are written
//!
//! ## What this is
//!
//! The requirement spelling a Cargo write uses, the bounds it may cross, and
//! the crates it must leave alone.
//!
//! ## Why it exists
//!
//! A Cargo requirement can be written many ways, and two passes that write
//! it differently produce a diff on every run. Fixing the spelling and the
//! exceptions here means every Cargo write in Land is the same write.
//!
//! ## What it refuses
//!
//! - A per-verb pin style: `PinStyle` is the only spelling a write may use.
//! - A silent skip: `Reject` names a crate the pass must leave alone, and a
//!   verb that ignores it is wrong rather than lenient.
//! - A toolchain decision: `IgnoreRustVersion` says whether the pass may cross
//!   a `rust-version` bound, not what the toolchain is.

use serde::{Deserialize, Serialize};

/// How Cargo versions are written and which are refused.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Cargo")]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Whether a pass may move across an incompatible version bound.
	#[serde(default)]
	pub Incompatible:bool,

	/// Whether a pass may move past the manifest's `rust-version`.
	#[serde(default)]
	pub IgnoreRustVersion:bool,

	/// Whether a requirement is widened before it is rewritten.
	#[serde(default)]
	pub ExpandVersions:bool,

	/// The requirement spelling a write uses, such as `exact`.
	#[serde(default)]
	pub PinStyle:String,

	/// Crates the pass must leave at their current version.
	#[serde(default)]
	pub Reject:Vec<String>,

	/// Crates the pass may move even when another rule refuses them.
	#[serde(default)]
	pub Allow:Vec<String>,
}
