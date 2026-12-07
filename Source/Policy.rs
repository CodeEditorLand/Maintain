//! # Policy: the resolved dependency policy of Land
//!
//! ## What this is
//!
//! `Policy.json` after every default has been applied: every field present,
//! every nested shape a named type.
//!
//! ## Why it exists
//!
//! The file is the single authority for every version decision, and it is
//! allowed to be partial. Merging it over the defaults before it reaches
//! this shape is the guarantee: a partial file yields a complete policy, and
//! a complete policy is the only thing a verb ever sees.
//!
//! ## What it refuses
//!
//! - Optional fields at this level: after resolution there are none.
//! - A second mode list: `Mode` is the only place the three modes exist.
//! - Free-form nesting: every nested shape below has a named type.
//! - A version decided here: the policy names a rule, not a resolution.
//!
//! Exports: `Struct`, the entry shape; its relations are the child modules.

use serde::{Deserialize, Serialize};

pub mod Cargo;

pub mod Check;

pub mod Dangerous;

pub mod Describe;

pub mod Fallback;

pub mod Load;

pub mod Mode;

pub mod NPM;

pub mod Python;

pub mod Registry;

pub mod Run;

pub mod Schema;

pub mod Scope;

pub mod Verb;

pub mod Verify;

/// The complete, resolved dependency policy of Land.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The schema the file declares for an editor.
	#[serde(rename = "$schema", default)]
	pub Schema:Option<String>,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment:Option<String>,

	/// The policy format version.
	#[serde(default)]
	pub Version:u32,

	/// Which authority wins when the manifests and the policy disagree.
	pub Mode:Mode::Enum,

	/// Where Land looks for manifests.
	pub Scope:Scope::Struct,

	/// Which writes Land refuses unless the policy allows them.
	pub Dangerous:Dangerous::Struct,

	/// How Cargo versions are written.
	pub Cargo:Cargo::Struct,

	/// How npm versions are written.
	#[serde(rename = "npm")]
	pub NPM:NPM::Struct,

	/// How Python requirements are treated.
	pub Python:Python::Struct,

	/// What runs after a write.
	pub Verify:Verify::Struct,

	/// Where each chained dependency's version comes from.
	pub Registry:Registry::Struct,
}
