//! # Scenario::Conformance::Observe::Text::Basename: last path segment of one path text

/// Last path segment of one path text.
pub(in crate::Conformance) fn Fn(Text: &str) -> String {
	Text.replace('\\', "/").rsplit('/').next().unwrap_or("").to_string()
}
