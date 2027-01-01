//! # DeriveTrack::Track::Project::Selection: the disagreement, per domain
//!
//! ## Contract
//!
//! - `ProjectSelection`: for one domain, `Claimed` exact methods, `Implemented`
//!   operations, `Unimplemented` claims with no handler arm, and `Unclaimed`
//!   handlers no predicate form reaches.
//! - `MUST` keep `Unclaimed` computed against every predicate form, not just
//!   the exact claims (mechanism: `Extract::Compare::Accepts::Fn`).
//!
//! ## Limits
//!
//! - Does not decide whether a discrepancy is a defect.
//! - Does not repair or activate an unreachable handler.
//!
//! Because: a claim without a handler is a reachable failure and a handler
//! without a claim is dead code, and neither is visible from either file
//! alone.

/// One domain's claimed and implemented sets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSelection {
	/// The domain's module name.
	pub Domain: String,

	/// The exact methods its predicate claims.
	pub Claimed: Vec<String>,

	/// The operations its handler implements.
	pub Implemented: Vec<String>,

	/// Claimed exactly, but with no handler arm.
	pub Unimplemented: Vec<String>,

	/// Implemented, but no predicate form accepts it.
	pub Unclaimed: Vec<String>,
}

/// Validates one ProjectSelection row: Domain is required.
pub fn Validate_ProjectSelection(
	Body: &ProjectSelection,
) -> Result<(), String> {
	if Body.Domain.trim().is_empty() {
		return Err(String::from(
			"DeriveTrackProjectSelection: Domain is required",
		));
	}

	Ok(())
}

// Canonical DeriveTrackProjectSelection Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectSelectionKind,
	"DeriveTrackProjectSelection",
	ProjectSelection,
	Columns =
		["Domain", "Claimed", "Implemented", "Unimplemented", "Unclaimed"],
	Validate = Validate_ProjectSelection
);

/// Canonical Container row for one ProjectSelection.
pub type ProjectSelectionContainer = Carrier::Row<ProjectSelectionKind>;

impl ProjectSelection {
	/// Wraps this ProjectSelection row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectSelectionContainer {
		ProjectSelectionContainer::From_Body(
			format!("DeriveTrackProjectSelection:{}", self.Domain),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
