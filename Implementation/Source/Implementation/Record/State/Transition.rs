//! # Implementation::Record::State::Transition: One state-machine transition.
//!
//! ## Contract
//!
//! - `StateTransition`: One state-machine transition.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::State`; the parent module owns the
//!   shared contract.

/// One state-machine transition.
#[derive(Clone, Serialize)]
pub struct StateTransition {
	/// The source state or `Any`.
	pub From: String,

	/// The event that moves the row.
	pub Event: String,

	/// The destination state (or alternatives).
	pub To: String,

	/// The guard the transition requires.
	pub Guard: String,
}

/// Validates one StateTransition row: From is required.
pub fn Validate_StateTransition(Body: &StateTransition) -> Result<(), String> {
	if Body.From.trim().is_empty() {
		return Err(String::from(
			"ImplementationStateTransition: From is required",
		));
	}

	Ok(())
}

// Canonical ImplementationStateTransition Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	StateTransitionKind,
	"ImplementationStateTransition",
	StateTransition,
	Columns = ["From", "Event", "To", "Guard"],
	Validate = Validate_StateTransition
);

/// Canonical Container row for one StateTransition.
pub type StateTransitionContainer = Carrier::Row<StateTransitionKind>;

impl StateTransition {
	/// Wraps this StateTransition row as one canonical Container row.
	pub fn As_Container(&self) -> StateTransitionContainer {
		StateTransitionContainer::From_Body(
			format!("ImplementationStateTransition:{}", self.From),
			self.clone(),
		)
	}
}

use serde::Serialize;
