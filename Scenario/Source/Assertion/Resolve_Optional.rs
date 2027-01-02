//! # Scenario::Assertion::Resolve_Optional: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Resolve_Optional` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Resolves an optional path, returning the root value when absent.
pub(super) fn Fn(Actual: &Value, Path: Option<&str>) -> Option<Value> {
	match Path {
		Some(Text) => Resolve_Path(Actual, Text),

		None => Some(Actual.clone()),
	}
}


use serde_json::Value;

use super::Resolve_Path::Fn as Resolve_Path;
