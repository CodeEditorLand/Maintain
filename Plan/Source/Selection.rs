//! # Plan::Selection: one subject the plan selects
//!
//! ## Contract
//!
//! - `PlanSelection`: one subject the plan selects: `ID` (serde `ID`) and `Digest`.
//!
//! ## Limits
//!
//! - A plain data shape; `Write::Fn` orders and deduplicates by `ID`.

/// One subject the plan selects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanSelection {

	/// The subject's key, pinned to the plan file's `ID` spelling.
	#[serde(rename = "ID")]
	pub ID: String,

	/// What is expected to be observed, or empty when nothing is expected yet.
	pub Digest: String,
}

/// Validates one selected subject: ID is required.
pub fn Validate_Selection(Body: &PlanSelection) -> Result<(), String> {

	if Body.ID.trim().is_empty() {
		return Err(String::from("plan selection: ID is required"));
	}

	Ok(())
}

// Canonical plan-selection Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	SelectionKind,

	"PlanSelection",

	PlanSelection,

	Columns = ["ID", "Digest"],

	Validate = Validate_Selection
);

/// Canonical Container row for one selected subject.
pub type SelectionContainer = Carrier::Row<SelectionKind>;

impl PlanSelection {

	/// Wraps this selected subject as one canonical Container row.
	pub fn As_Container(&self) -> SelectionContainer {
		SelectionContainer::From_Body(
			format!("PlanSelection:{}", self.ID),

			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
