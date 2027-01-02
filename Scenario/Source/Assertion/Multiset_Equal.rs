//! # Scenario::Assertion::Multiset_Equal: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Multiset_Equal` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Ordered-insensitive equality honoring duplicate counts.
pub(super) fn Fn(Left: &[Value], Right: &[Value]) -> bool {
	if Left.len() != Right.len() {
		return false;
	}

	let mut Left_Keys: Vec<String> = Left.iter().map(Canonical).collect();

	let mut Right_Keys: Vec<String> = Right.iter().map(Canonical).collect();

	Left_Keys.sort();

	Right_Keys.sort();

	Left_Keys == Right_Keys
}


use serde_json::Value;

use super::Canonical::Fn as Canonical;
