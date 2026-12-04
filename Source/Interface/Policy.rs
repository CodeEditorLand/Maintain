//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Policy.rs
//=============================================================================//
// Module: Policy
//
// Brief Description: The resolved dependency policy of Land.
//
// WHY THIS EXISTS:
// ================
//
// `Policy.json` at the Land root is the single authority for every version
// decision. This type is that file after every default has been applied:
// every field is present, so a verb never asks whether a value was set and
// never carries a second copy of a fallback.
//
// The file is merged over the defaults before it reaches this shape. That
// order is the guarantee: a partial file yields a complete policy, and a
// complete policy is the only thing a verb ever sees.
//
// WHAT IT REFUSES:
// ================
//
// - Optional fields at this level: after resolution there are none. The
//   absence of a key is the loader's problem, not a verb's.
// - A second mode list: `Mode` is the only place the three modes exist.
// - Free-form nesting: every nested shape below has a named type.
// - A version decided here: the policy names a rule, not a resolution.
//
// Exports: `Policy`, the entry shape; its relations are the child modules.
//=============================================================================//

use serde::{Deserialize, Serialize};

pub mod Cargo;
pub mod Dangerous;
pub mod Mode;
pub mod NPM;
pub mod Python;
pub mod Registry;
pub mod Scope;
pub mod Verify;

/// The complete, resolved dependency policy of Land.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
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
	pub Mode:Mode::Mode,

	/// Where Land looks for manifests.
	pub Scope:Scope::Scope,

	/// Which writes Land refuses unless the policy allows them.
	pub Dangerous:Dangerous::Dangerous,

	/// How Cargo versions are written.
	pub Cargo:Cargo::Cargo,

	/// How npm versions are written.
	#[serde(rename = "npm")]
	pub NPM:NPM::NPM,

	/// How Python requirements are treated.
	pub Python:Python::Python,

	/// What runs after a write.
	pub Verify:Verify::Verify,

	/// Where each chained dependency's version comes from.
	pub Registry:Registry::Registry,
}
