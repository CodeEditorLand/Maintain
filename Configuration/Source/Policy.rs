//! # Policy: the compiled dependency policy of Land
//!
//! ## Contract
//!
//! - `Struct`: the complete policy every verb reads; each key takes its
//!   `Policy::Fallback` default and `Policy::Defaults::Fn` constructs it.
//! - `MUST` keep one mode type: `Mode::Enum` is the only place the three modes
//!   exist.
//! - `MUST` keep the wire spelling: `#[serde(rename_all = "camelCase")]`, with
//!   `$schema` for `Schema` and `npm` for `NPM` (mechanism: serde attributes).
//! - `Schema` and `Comment` are the only optional fields; both default to
//!   `None` (mechanism: `Option` and `#[serde(default)]`).
//! - Refuses a partial document: only `Schema`, `Comment` and `Version` carry
//!   `#[serde(default)]`, so a document missing any other field fails
//!   deserialization (mechanism: serde).
//!
//! ## Limits
//!
//! - Nothing at this level beyond the field types: the child modules own the
//!   defaults and the scope.
//!
//! Because: `Policy.json` is retired; the policy is the compiled defaults, so
//! a verb never depends on a file in the tree.

pub mod Cargo;

pub mod Dangerous;

pub mod Defaults;

pub mod Describe;

pub mod Fallback;

pub mod Mode;

pub mod NPM;

pub mod Python;

pub mod Registry;

pub mod Scope;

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

	/// Which authority decides a version: the manifests, the committed tree
	/// or the registry.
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

use serde::{Deserialize, Serialize};
