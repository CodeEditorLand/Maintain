//! # Policy::Dangerous: which writes Land refuses
//!
//! ## Contract
//!
//! - `PolicyDangerous`: the boundary around the vendored fork roots and the
//!   dependents of anything inside them.
//! - `Dependents` MUST be false unless a caller sets it (mechanism:
//!   `#[serde(default)]` on a `bool`, and `Policy::Defaults::Fn` sets false).
//! - `Repos` names the vendored fork roots a walk may enter when `Dependents`
//!   is true (mechanism: `Policy::Scope::Discover::Fences`).
//! - Refuses a write to a manifest inside `Dependency/` while `Dependents` is
//!   false (mechanism: `Update::Planning::Refuse::Fn` returns a refusal).
//!
//! ## Limits
//!
//! - `Allow` is carried in the schema and the default policy; no verb reads it
//!   yet.
//! - `Repos` entries are paths relative to the Land root, not globs.
//!
//! Because: an upstream bump can break a patch, so the boundary is stated
//! once and asked before a write.

/// Which writes Land refuses unless the policy allows them.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Dangerous")]
#[serde(rename_all = "camelCase")]
pub struct PolicyDangerous {
	/// Whether a write may touch a dependent of a protected root.
	#[serde(default)]
	pub Dependents: bool,

	/// Directory names the policy exempts from the protected boundary.
	#[serde(default)]
	pub Allow: Vec<String>,

	/// Vendored fork roots a write may enter when `Dependents` is true.
	#[serde(default)]
	pub Repos: Vec<String>,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment: Option<String>,
}

use serde::{Deserialize, Serialize};
