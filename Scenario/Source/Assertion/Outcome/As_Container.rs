//! # Scenario::Assertion::Outcome::As_Container: wrap one Outcome row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl Outcome` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Outcome`.

impl super::Struct::Struct {
	/// Wraps this Outcome row as one canonical Container row.
	pub fn As_Container(&self) -> OutcomeContainer {
		OutcomeContainer::From_Body(
			format!("ScenarioOutcome:{}", self.Schema),
			self.clone(),
		)
	}
}


use super::Type::Type as OutcomeContainer;
