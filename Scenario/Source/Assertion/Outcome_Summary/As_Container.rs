//! # Scenario::Assertion::Outcome_Summary::As_Container: wrap one Outcome_Summary row as a Container row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl Outcome_Summary` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Outcome_Summary`.

impl super::Struct::Struct {
	/// Wraps this Outcome_Summary row as one canonical Container row.
	pub fn As_Container(&self) -> Outcome_SummaryContainer {
		Outcome_SummaryContainer::From_Body(
			format!("ScenarioOutcome_Summary:{}", self.Total),
			self.clone(),
		)
	}
}


use super::Type::Type as Outcome_SummaryContainer;
