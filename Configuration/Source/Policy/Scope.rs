//! # Policy::Scope: where Land looks for manifests
//!
//! ## Contract
//!
//! - `Struct { Roots, Extra, Exclude, Comment }`: the two decisions a walk
//!   needs - where to start (`Roots`, `Extra`) and what to walk past
//!   (`Exclude`) - plus the prose `Comment`.
//! - Refuses a manifest list and a depth limit: discovery is automatic from the
//!   roots and exclusions (mechanism: type - no manifest or depth field
//!   exists).
//!
//! ## Limits
//!
//! - Does not name individual manifests; a new crate or package joins the pass
//!   by existing.
//! - Does not bound walk depth beyond the roots and exclusions.
//!
//! Because: discovery is automatic once the roots are known, so a verb never
//! hardcodes a directory name of its own.

pub mod Discover;

pub mod Show;

/// Where Land looks for manifests and what it walks past.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Scope")]
#[serde(rename_all = "camelCase")]
pub struct PolicyScopeRow {
	/// Directories to start from, relative to the Land root.
	#[serde(default)]
	pub Roots: Vec<String>,

	/// Directories to add to the roots without editing them.
	#[serde(default)]
	pub Extra: Vec<String>,

	/// Directory names the walk never enters.
	#[serde(default)]
	pub Exclude: Vec<String>,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment: Option<String>,
}

use serde::{Deserialize, Serialize};
