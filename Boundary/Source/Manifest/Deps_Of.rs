//! # Boundary::Manifest::Deps_Of: forbidden Cargo dependencies
//!
//! ## Contract
//!
//! - `Fn(Manifest) -> Vec<String>`: forbidden dependency names declared under
//!   `[dependencies]`, `[build-dependencies]` or `[dev-dependencies]`.
//!
//! ## Limits
//!
//! - An unparsable manifest yields an empty list.

/// Forbidden dependency names declared in a Cargo manifest.
pub fn Fn(Manifest: &str) -> Vec<String> {
	let Ok(Parsed) = toml::from_str::<Value>(Manifest) else {
		return Vec::new();
	};

	let mut Out: Vec<String> = Vec::new();

	for Section in ["dependencies", "build-dependencies", "dev-dependencies"] {
		let Some(Table) = Parsed.get(Section).and_then(Value::as_table) else {
			continue;
		};

		for Name in Table.keys() {
			if ForbiddenDeps::Const.contains(&Name.as_str()) {
				Out.push(format!("[{Section}]:{Name}"));
			}
		}
	}

	Out
}

use toml::Value;

use super::super::Contract::ForbiddenDeps;
