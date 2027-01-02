//! # Scenario::Assertion::Require_Path: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Require_Path` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Refuses an empty required path.
pub(super) fn Fn(Kind: &str, Path: &str) -> Result<(), String> {
	if Path.trim().is_empty() {
		return Err(format!("assertion {Kind} needs a path"));
	}

	Ok(())
}

