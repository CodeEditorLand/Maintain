//! # Implementation::Record::State::StateRow: One state of the implementation-state machine.
//!
//! ## Contract
//!
//! - `StateStateRowRow`: One state of the implementation-state machine.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::State`; the parent module owns the
//!   shared contract.

/// One state of the implementation-state machine.
#[derive(Clone, Serialize)]
pub struct StateStateRowRow {
	/// The state name.
	pub Name: String,

	/// What the state means for one row.
	pub Meaning: String,
}

/// Validates one StateStateRowRow row: Name is required.
pub fn Validate_StateStateRowRow(
	Body: &StateStateRowRow,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"ImplementationStateStateRowRow: Name is required",
		));
	}

	Ok(())
}

// Canonical ImplementationStateStateRowRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	StateStateRowRowKind,
	"ImplementationStateStateRowRow",
	StateStateRowRow,
	Columns = ["Name", "Meaning"],
	Validate = Validate_StateStateRowRow
);

/// Canonical Container row for one StateStateRowRow.
pub type StateStateRowRowContainer = Carrier::Row<StateStateRowRowKind>;

impl StateStateRowRow {
	/// Wraps this StateStateRowRow row as one canonical Container row.
	pub fn As_Container(&self) -> StateStateRowRowContainer {
		StateStateRowRowContainer::From_Body(
			format!("ImplementationStateStateRowRow:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::Serialize;
