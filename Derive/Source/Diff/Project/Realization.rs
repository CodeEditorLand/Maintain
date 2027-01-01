//! # Derive::Diff::Project::Realization: one selectable diff backend
//!
//! ## Contract
//!
//! - `ProjectRealization`: one member of the `linesDiffComputers` factory: the
//!   selector `Name` and the producing `Expression` form.
//! - `MUST NOT` claim what a backend computes: only the selector and expression
//!   form are stored (mechanism: type).
//!
//! ## Limits
//!
//! - Does not record a guessed factory body; only the expression's form is
//!   recorded.
//! - Does not evaluate or compare the backend.

/// One selectable realization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRealization {
	/// The selector name, as the factory spells it.
	pub Name: String,

	/// The form of the producing expression: `Arrow`, `Call`, `New`, `Other`.
	pub Expression: String,
}

/// Validates one ProjectRealization row: Name is required.
pub fn Validate_ProjectRealization(
	Body: &ProjectRealization,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveProjectRealization: Name is required"));
	}

	Ok(())
}

// Canonical DeriveProjectRealization Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectRealizationKind,
	"DeriveProjectRealization",
	ProjectRealization,
	Columns = ["Name", "Expression"],
	Validate = Validate_ProjectRealization
);

/// Canonical Container row for one ProjectRealization.
pub type ProjectRealizationContainer = Carrier::Row<ProjectRealizationKind>;

impl ProjectRealization {
	/// Wraps this ProjectRealization row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectRealizationContainer {
		ProjectRealizationContainer::From_Body(
			format!("DeriveProjectRealization:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
