//! # ValidateModel::Parse::TOML::Split_Csv: leaf

/// Split a comma-separated feature string into trimmed non-empty items.
pub fn Fn(Value: &str) -> Vec<String> {
	Value
		.split(',')
		.map(str::trim)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.collect()
}
