//! # DeriveRuntime::Runtime::Project::Resolution: does the cache satisfy a pin?
//!
//! ## Contract
//!
//! - `ProjectResolution`: one requirement on one architecture: `Requirement`,
//!   `Arch`, `Satisfied`, and `Actual` (what the cache holds under the
//!   requirement's major, if anything).
//! - `MUST` set `Satisfied` only when `Actual` equals `Requirement` exactly
//!   (mechanism: equality comparison in `Resolve::Fn`).
//!
//! ## Limits
//!
//! - Does not treat a newer or older patch as satisfying an exact pin.
//! - Does not compare more than one architecture; `Arch` names the one checked.
//!
//! Because: "Node 24 is vendored" and "Node 24.22.3 is vendored" are different
//! facts, and the difference is invisible while the cache is read by directory
//! name.

/// One requirement checked against one architecture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectResolution {
	/// The exact version required, without the leading `v`.
	pub Requirement: String,

	/// The architecture checked.
	pub Arch: String,

	/// Whether the cache holds exactly that version.
	pub Satisfied: bool,

	/// What the cache holds under the requirement's major, if anything.
	pub Actual: Option<String>,
}

/// Validates one ProjectResolution row: Requirement is required.
pub fn Validate_ProjectResolution(
	Body: &ProjectResolution,
) -> Result<(), String> {
	if Body.Requirement.trim().is_empty() {
		return Err(String::from(
			"DeriveRuntimeProjectResolution: Requirement is required",
		));
	}

	Ok(())
}

// Canonical DeriveRuntimeProjectResolution Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectResolutionKind,
	"DeriveRuntimeProjectResolution",
	ProjectResolution,
	Columns = ["Requirement", "Arch", "Satisfied", "Actual"],
	Validate = Validate_ProjectResolution
);

/// Canonical Container row for one ProjectResolution.
pub type ProjectResolutionContainer = Carrier::Row<ProjectResolutionKind>;

impl ProjectResolution {
	/// Wraps this ProjectResolution row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectResolutionContainer {
		ProjectResolutionContainer::From_Body(
			format!("DeriveRuntimeProjectResolution:{}", self.Requirement),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
