//! # DeriveRuntime::Runtime::Project::Entry: one acquired runtime
//!
//! ## Contract
//!
//! - `ProjectEntryRow`: one cache entry: `Arch`, the major-version directory
//!   `Major`, and the exact installed `Version` without its leading `v`.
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
pub struct ProjectEntryRow {
	/// The target architecture, as the cache spells it.
	pub Arch: String,

	/// The major-version directory.
	pub Major: u32,

	/// The exact version installed there, without the leading `v`.
	pub Version: String,
}

/// Validates one ProjectEntryRow row: Arch is required.
pub fn Validate_ProjectEntryRow(Body: &ProjectEntryRow) -> Result<(), String> {
	if Body.Arch.trim().is_empty() {
		return Err(String::from(
			"DeriveRuntimeProjectEntryRow: Arch is required",
		));
	}

	Ok(())
}

// Canonical DeriveRuntimeProjectEntryRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectEntryRowKind,
	"DeriveRuntimeProjectEntryRow",
	ProjectEntryRow,
	Columns = ["Arch", "Major", "Version"],
	Validate = Validate_ProjectEntryRow
);

/// Canonical Container row for one ProjectEntryRow.
pub type ProjectEntryRowContainer = Carrier::Row<ProjectEntryRowKind>;

impl ProjectEntryRow {
	/// Wraps this ProjectEntryRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectEntryRowContainer {
		ProjectEntryRowContainer::From_Body(
			format!("DeriveRuntimeProjectEntryRow:{}", self.Arch),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
