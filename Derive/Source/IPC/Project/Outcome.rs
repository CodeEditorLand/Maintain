//! # Derive::IPC::Project::Outcome: what the call returns
//!
//! ## Contract
//!
//! - `Outcome`: one operation's result `Type` as the annotation writes it, and
//!   whether the declaration returns a promise (`Asynchronous`).
//! - `MUST NOT` lower the type: the annotation's text is the fact (mechanism:
//!   `String` field).
//!
//! ## Limits
//!
//! - Does not decide whether a particular consumer awaits the result;
//!   `Asynchronous` states the declaration only.

/// What one protocol operation returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectOutcomeRow {
	/// The result type, exactly as the annotation writes it.
	pub Type: String,

	/// Whether the declaration returns a promise.
	pub Asynchronous: bool,
}

/// Validates one ProjectOutcomeRow row: Type is required.
pub fn Validate_ProjectOutcomeRow(
	Body: &ProjectOutcomeRow,
) -> Result<(), String> {
	if Body.Type.trim().is_empty() {
		return Err(String::from("DeriveProjectOutcomeRow: Type is required"));
	}

	Ok(())
}

// Canonical DeriveProjectOutcomeRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectOutcomeRowKind,
	"DeriveProjectOutcomeRow",
	ProjectOutcomeRow,
	Columns = ["Type", "Asynchronous"],
	Validate = Validate_ProjectOutcomeRow
);

/// Canonical Container row for one ProjectOutcomeRow.
pub type ProjectOutcomeRowContainer = Carrier::Row<ProjectOutcomeRowKind>;

impl ProjectOutcomeRow {
	/// Wraps this ProjectOutcomeRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectOutcomeRowContainer {
		ProjectOutcomeRowContainer::From_Body(
			format!("DeriveProjectOutcomeRow:{}", self.Type),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
