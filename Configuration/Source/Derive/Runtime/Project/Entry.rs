//! # Derive::Runtime::Project::Entry: one acquired runtime
//!
//! ## What this is
//!
//! A single cache entry: the architecture, the major-version directory it lives
//! under, and the exact version the download actually installed.
//!
//! ## Why it exists
//!
//! The directory name states a major; the version states a patch. SideCar's
//! cache is keyed by the first, so only the second can answer whether a pinned
//! requirement is satisfied.
//!
//! ## What it refuses
//!
//! - A digest claim: the cache records a version string, not an artifact
//!   digest.
//! - A "latest" reading: the entry is what is on disk, not what is available.

use serde::{Deserialize, Serialize};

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
