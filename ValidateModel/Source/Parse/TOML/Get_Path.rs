//! # ValidateModel::Parse::TOML::Get_Path: leaf

/// Read a dotted path from parsed TOML.
pub fn Fn<'a>(
	Value: &'a toml::Value,

	Keys: &[&str],
) -> Option<&'a toml::Value> {
	let mut Target = Value;

	for Key in Keys {
		Target = Target.as_table()?.get(*Key)?;
	}

	Some(Target)
}
