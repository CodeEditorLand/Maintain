//! # Implementation::Record::State::Flight: One active change and the paths it owns.
//!
//! ## Contract
//!
//! - `StateFlight`: One active change and the paths it owns.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::State`; the parent module owns the
//!   shared contract.

/// One active change and the paths it owns.
#[derive(Clone, Serialize, Deserialize)]
pub struct StateFlight {
	/// The active change id.
	pub Task: String,

	/// The agent owning the task.
	pub Agent: String,

	/// The task state.
	pub State: String,

	/// The repository-relative write scopes.
	pub Scope: Vec<String>,

	/// The ledger areas the task affects.
	pub Affects: Vec<String>,
}

/// Validates one StateFlight row: Task is required.
pub fn Validate_StateFlight(Body: &StateFlight) -> Result<(), String> {
	if Body.Task.trim().is_empty() {
		return Err(String::from(
			"ImplementationStateFlight: Task is required",
		));
	}

	Ok(())
}

// Canonical ImplementationStateFlight Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	StateFlightKind,
	"ImplementationStateFlight",
	StateFlight,
	Columns = ["Task", "Agent", "State", "Scope", "Affects"],
	Validate = Validate_StateFlight
);

/// Canonical Container row for one StateFlight.
pub type StateFlightContainer = Carrier::Row<StateFlightKind>;

impl StateFlight {
	/// Wraps this StateFlight row as one canonical Container row.
	pub fn As_Container(&self) -> StateFlightContainer {
		StateFlightContainer::From_Body(
			format!("ImplementationStateFlight:{}", self.Task),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
