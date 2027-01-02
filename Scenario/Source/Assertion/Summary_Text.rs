//! # Scenario::Assertion::Summary_Text: one public assertion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Summary_Text` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// One-line summary plus every failed assertion message.
pub fn Fn(Outcome: &Outcome) -> String {
	let mut Text = format!(
		"assertions {}/{} passed",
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

use super::Outcome::Struct as Outcome;
