//! # Scenario::Assertion::Parse_Selector: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Parse_Selector` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Parses one bracket selector.
pub(super) fn Fn(Text: &str) -> Option<Selector> {
	let Trimmed = Text.trim();

	if let Ok(Index) = Trimmed.parse::<usize>() {
		return Some(Selector::Index(Index));
	}

	let (Key, Value) = Trimmed.split_once('=')?;

	Some(Selector::Filter {
		Key: Key.trim().to_string(),

		Expected: Unquote(Value.trim()),
	})
}


use serde_json::Value;

use super::Unquote::Fn as Unquote;
use super::Selector::Enum as Selector;
