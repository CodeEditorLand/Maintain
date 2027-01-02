//! # Scenario::Conformance::Outcome::Summary_Text: render one-line summary plus every failed invariant message

/// One-line summary plus every failed invariant message.
pub fn Fn(Outcome: &Outcome) -> String {
	let mut Text = format!(
		"invariants {}/{} passed",
		Outcome.Summary.Passed, Outcome.Summary.Total
	);

	for Item in &Outcome.Results {
		if !Item.Pass {
			let _ = write!(Text, "; {} failed: {}", Item.ID, Item.Message);
		}
	}

	Text
}

use std::fmt::Write as _;

use crate::Assertion::Outcome::Struct as Outcome;
