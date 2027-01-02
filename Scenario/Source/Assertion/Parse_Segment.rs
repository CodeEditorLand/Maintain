//! # Scenario::Assertion::Parse_Segment: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Parse_Segment` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Parses one path segment into its property name and selectors.
pub(super) fn Fn(Segment: &str) -> Option<(String, Vec<Selector>)> {
	let mut Name = String::new();

	let mut Selectors: Vec<Selector> = Vec::new();

	let mut Characters = Segment.chars();

	while let Some(Character) = Characters.next() {
		if Character == '[' {
			let mut Inside = String::new();

			let mut Closed = false;

			for Next in Characters.by_ref() {
				if Next == ']' {
					Closed = true;

					break;
				}

				Inside.push(Next);
			}

			if !Closed {
				return None;
			}

			Selectors.push(Parse_Selector(&Inside)?);
		} else {
			Name.push(Character);
		}
	}

	Some((Name, Selectors))
}


use super::Parse_Selector::Fn as Parse_Selector;
use super::Selector::Enum as Selector;
