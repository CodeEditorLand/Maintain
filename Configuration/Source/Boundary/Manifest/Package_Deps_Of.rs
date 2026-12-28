//! # Boundary::Manifest::Package_Deps_Of: forbidden package.json dependencies
//!
//! ## Contract
//!
//! - `Fn(Manifest) -> Vec<String>`: forbidden package names declared under
//!   `dependencies`, `devDependencies`, `peerDependencies` or
//!   `optionalDependencies` in a `package.json` manifest.
//!
//! ## Limits
//!
//! - An unparsable manifest yields an empty list.

/// Forbidden package names declared in a `package.json` manifest.
pub fn Fn(Manifest:&str) -> Vec<String> {

	let Ok(Parsed) = Manifest.parse::<serde_json::Value>() else {
		return Vec::new();
	};

	let mut Out:Vec<String> = Vec::new();

	for Section in [
		"dependencies",

		"devDependencies",

		"peerDependencies",

		"optionalDependencies",
	] {
		let Some(Table) =
			Parsed.get(Section).and_then(serde_json::Value::as_object)

		else {
			continue;
		};

		for Name in Table.keys() {
			if super::Forbidden_Package::Fn(Name) {
				Out.push(format!("{Section}:{Name}"));
			}
		}
	}

	Out.sort();

	Out
}
