//! # Test::Validate::Support::TOML::Escape_Basic: Escape a TOML basic string literal.

/// Escape a TOML basic string literal.
pub(crate) fn Fn(Value: &str) -> String {
	let Escaped = Value
		.replace('\\', "\\\\")
		.replace('"', "\\\"")
		.replace('\n', "\\n")
		.replace('\r', "\\r")
		.replace('\t', "\\t");

	format!("\"{Escaped}\"")
}
