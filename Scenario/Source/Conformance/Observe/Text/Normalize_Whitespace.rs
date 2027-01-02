//! # Scenario::Conformance::Observe::Text::Normalize_Whitespace: collapse whitespace runs to single spaces

/// Collapse whitespace runs to single spaces.
pub(in crate::Conformance) fn Fn(Text: &str) -> String {
	Text.split_whitespace().collect::<Vec<_>>().join(" ")
}
