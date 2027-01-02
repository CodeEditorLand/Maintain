//! # ValidateModel::Parse::TOML::Feature_Table: leaf

/// The `[features]` table of a parsed Cargo manifest as name → items.
pub fn Fn(Manifest: &toml::Value) -> BBTreeMap<String, Vec<String>> {
	let mut Out: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	if let Some(Features) =
		Manifest.get("features").and_then(toml::Value::as_table)
	{
		for (Name, Value) in Features {
			Out.insert(
				Name.clone(),
				match Value.as_array() {
					Some(Array) => {
						Array
							.iter()
							.filter_map(toml::Value::as_str)
							.map(str::to_string)
							.collect()
					},

					None => Vec::new(),
				},
			);
		}
	}

	Out
}

use bbtree::unsync::{BBTreeMap};
