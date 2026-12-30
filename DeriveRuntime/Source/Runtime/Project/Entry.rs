//! # DeriveRuntime::Runtime::Project::Entry: one acquired runtime
//!
//! ## Contract
//!
//! - `Struct`: one cache entry: `Arch`, the major-version directory `Major`,
//!   and the exact installed `Version` without its leading `v`.
//! - `MUST` carry the exact installed version, not the directory's major
//!   (mechanism: separate `Major` and `Version` fields).
//!
//! ## Limits
//!
//! - Does not claim an artifact digest; the cache records a version string.
//! - Does not describe what is available; an entry is what is on disk.
//!
//! Because: the directory name states a major and the version states a patch,
//! and only the second can answer whether a pinned requirement is satisfied.

/// One acquired runtime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The target architecture, as the cache spells it.
	pub Arch:String,

	/// The major-version directory.
	pub Major:u32,

	/// The exact version installed there, without the leading `v`.
	pub Version:String,
}

use serde::{Deserialize, Serialize};
