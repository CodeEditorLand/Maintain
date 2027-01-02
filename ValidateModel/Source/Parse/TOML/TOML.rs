//! # ValidateModel::Parse::TOML::TOML: leaf

/// Parse TOML text with the `toml` crate.
pub fn Fn(Text: &str, Source: &str) -> Result<toml::Value, String> {
	toml::from_str::<toml::Value>(Text)
		.map_err(|Error| format!("{Source}: {Error}"))
}
