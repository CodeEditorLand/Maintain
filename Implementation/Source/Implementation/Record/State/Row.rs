//! # Implementation::Record::State::Row: One implementation-state row.
//!
//! ## Contract
//!
//! - `StateRowRow`: One implementation-state row.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::State`; the parent module owns the
//!   shared contract.

/// One implementation-state row.
#[derive(Clone, Serialize)]
pub struct StateRowRow {
	/// Stable row identifier.
	pub ID: String,

	/// The row kind (`Surface`, `Method`, `Handler`, `Claim`, `Route`,
	/// `TrackDomain`, `RelayMethod`, `Event`, `Channel`, `Fact` or `Proxy`).
	pub Kind: String,

	/// The derived implementation state.
	pub State: String,

	/// The row stage (`Authored`, `Derived` or `Generated`).
	pub Stage: String,

	/// The effective provider (`Native`, `Relay`, `Discard`, `Passthrough`,
	/// `Dispatch`, `IPC`, `Claim`, `Reverse`, `Sky`, `Fact`, `Proxy` or
	/// `None`).
	pub Provider: String,

	/// The owning Element.
	pub Owner: String,

	/// The repository-relative evidence path.
	pub Path: String,

	/// The evidence rows.
	pub Evidence: Vec<String>,

	/// Whether an active change owns the path.
	pub InFlight: bool,

	/// The active change id, empty when none.
	pub Task: String,
}

/// Validates one StateRowRow row: ID is required.
pub fn Validate_StateRowRow(Body: &StateRowRow) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("ImplementationStateRowRow: ID is required"));
	}

	Ok(())
}

// Canonical ImplementationStateRowRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	StateRowRowKind,
	"ImplementationStateRowRow",
	StateRowRow,
	Columns = [
		"ID", "Kind", "State", "Stage", "Provider", "Owner", "Path",
		"Evidence", "InFlight", "Task"
	],
	Validate = Validate_StateRowRow
);

/// Canonical Container row for one StateRowRow.
pub type StateRowRowContainer = Carrier::Row<StateRowRowKind>;

impl StateRowRow {
	/// Wraps this StateRowRow row as one canonical Container row.
	pub fn As_Container(&self) -> StateRowRowContainer {
		StateRowRowContainer::From_Body(
			format!("ImplementationStateRowRow:{}", self.ID),
			self.clone(),
		)
	}
}

use serde::Serialize;
