//! # Knowledge::Round::Outcome: how one run ended
//!
//! ## Contract
//!
//! - `RoundOutcomeRow`: rounds that ran, whether the run converged or
//!   oscillated, and the state hash it ended on.
//! - `Display`: renders the outcome as `converged|oscillated|unsettled after N
//!   round(s), state ...`.
//!
//! ## Limits
//!
//! - Does not interpret the state hash; equality is `String` equality.
//!
//! Schema index: `Outcome` declares its struct and its `Display`
//! implementation.

#[path = "Outcome/ImplDisplay.rs"]
pub mod ImplDisplay;

/// How one run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundOutcomeRow {
	/// Rounds that actually ran.
	pub Rounds: u64,

	/// True when a round left the state unchanged.
	pub Converged: bool,

	/// True when a state hash repeated an earlier round's, which is a cycle.
	pub Oscillated: bool,

	/// The state hash the run ended on.
	pub State: String,
}

/// Validates one RoundOutcomeRow row: State is required.
pub fn Validate_RoundOutcomeRow(Body: &RoundOutcomeRow) -> Result<(), String> {
	if Body.State.trim().is_empty() {
		return Err(String::from(
			"KnowledgeCoreRoundOutcomeRow: State is required",
		));
	}

	Ok(())
}

// Canonical KnowledgeCoreRoundOutcomeRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RoundOutcomeRowKind,
	"KnowledgeCoreRoundOutcomeRow",
	RoundOutcomeRow,
	Columns = ["Rounds", "Converged", "Oscillated", "State"],
	Validate = Validate_RoundOutcomeRow
);

/// Canonical Container row for one RoundOutcomeRow.
pub type RoundOutcomeRowContainer = Carrier::Row<RoundOutcomeRowKind>;

impl RoundOutcomeRow {
	/// Wraps this RoundOutcomeRow row as one canonical Container row.
	pub fn As_Container(&self) -> RoundOutcomeRowContainer {
		RoundOutcomeRowContainer::From_Body(
			format!("KnowledgeCoreRoundOutcomeRow:{}", self.State),
			self.clone(),
		)
	}
}
