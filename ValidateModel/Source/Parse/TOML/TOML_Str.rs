//! # ValidateModel::Parse::TOML::TOML_Str: leaf

/// One string value of an optional TOML entry.
pub fn Fn(Value: Option<&toml::Value>) -> Option<String> {
	Value.and_then(toml::Value::as_str).map(str::to_string)
}
