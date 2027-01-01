//! # Update::Planning::Plan::Model::Intent: which pass a plan serves
//!
//! ## Contract
//!
//! - `ModelIntent`: the three passes a plan can serve: `Update`, `Pin` and
//!   `Install`.
//! - `MUST` stay a closed set: a fourth intent fails to compile at every
//!   `match` (mechanism: enum).
//! - Refuses a string or a mode: intent and mode are separate questions
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Names what the plan is for, never how to build it.
//! - Is not the verb; `Apply` runs whatever a plan decided.

/// Which pass a plan serves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelIntent {
	/// Move the versions: the commands first, then the writes.
	Update,

	/// Write only the versions Land decides itself.
	Pin,

	/// Install what the manifests already declare.
	Install,
}
