//! # Implementation::Record::State::Completed: One completed change reflected by this ledger refresh.
//!
//! ## Contract
//!
//! - `StateCompleted`: One completed change reflected by this ledger refresh.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::State`; the parent module owns the
//!   shared contract.

/// One completed change reflected by this ledger refresh.
#[derive(Clone, Serialize)]
pub struct StateCompleted {
	/// The active change id.
	pub Task: String,

	/// What the completion changed in the ledger inputs.
	pub Note: String,
}

/// Validates one StateCompleted row: Task is required.
pub fn Validate_StateCompleted(Body: &StateCompleted) -> Result<(), String> {
	if Body.Task.trim().is_empty() {
		return Err(String::from(
			"ImplementationStateCompleted: Task is required",
		));
	}

	Ok(())
}

// Canonical ImplementationStateCompleted Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	StateCompletedKind,
	"ImplementationStateCompleted",
	StateCompleted,
	Columns = ["Task", "Note"],
	Validate = Validate_StateCompleted
);

/// Canonical Container row for one StateCompleted.
pub type StateCompletedContainer = Carrier::Row<StateCompletedKind>;

impl StateCompleted {
	/// Wraps this StateCompleted row as one canonical Container row.
	pub fn As_Container(&self) -> StateCompletedContainer {
		StateCompletedContainer::From_Body(
			format!("ImplementationStateCompleted:{}", self.Task),
			self.clone(),
		)
	}
}

use serde::Serialize;
