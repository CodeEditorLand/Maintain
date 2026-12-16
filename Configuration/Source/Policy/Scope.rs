//! # Policy::Scope: where Land looks for manifests
//!
//! ## What this is
//!
//! The two decisions a walk needs: where to start, and what to walk past.
//!
//! ## Why it exists
//!
//! Discovery is automatic once the roots are known: every `Cargo.toml` and
//! `package.json` below a root is a candidate. Holding only the roots and
//! the exclusions means a verb never hardcodes a directory name of its own.
//!
//! ## What it refuses
//!
//! - A manifest list: the walk finds manifests, the scope does not name them,
//!   and a hand-written list would go stale on the first new crate.
//! - A depth limit: the walk is bounded by the roots and the exclusions.

use serde::{Deserialize, Serialize};

pub mod Discover;

pub mod Show;

/// Where Land looks for manifests and what it walks past.
#[derive(Debug, Clone, Deserialize, Serialize, schemars::JsonSchema)]
#[schemars(rename = "Scope")]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Directories to start from, relative to the Land root.
	#[serde(default)]
	pub Roots:Vec<String>,

	/// Directories to add to the roots without editing them.
	#[serde(default)]
	pub Extra:Vec<String>,

	/// Directory names the walk never enters.
	#[serde(default)]
	pub Exclude:Vec<String>,

	/// The prose the file carries for a human reader.
	#[serde(default)]
	pub Comment:Option<String>,
}
