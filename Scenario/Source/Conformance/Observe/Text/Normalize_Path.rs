//! # Scenario::Conformance::Observe::Text::Normalize_Path: normalize a Windows or POSIX path for comparison

/// Normalize a Windows or POSIX path for comparison.
pub(in crate::Conformance) fn Fn(Text: &str) -> String {
	Text.trim().replace('\\', "/").trim_end_matches('/').to_ascii_lowercase()
}
