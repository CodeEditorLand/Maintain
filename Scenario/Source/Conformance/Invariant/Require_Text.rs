//! # Scenario::Conformance::Invariant::Require_Text: require one required invariant text field

/// Require one required invariant text field.
pub(super) fn Fn(Kind: &str, Field: &str, Text: &str) -> Result<(), String> {
	if Text.trim().is_empty() {
		return Err(format!("invariant {Kind} needs a {Field}"));
	}

	Ok(())
}
