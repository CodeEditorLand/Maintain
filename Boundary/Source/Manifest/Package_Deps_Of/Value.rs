//! # Boundary::Manifest::Package_Deps_Of::Value: forbidden package.json dependencies from a parsed document

/// Forbidden package names declared in a parsed `package.json` manifest.
pub fn Fn(Parsed:&serde_json::Value) -> Vec<String> {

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
			if super::super::Forbidden_Package::Fn(Name) {
				Out.push(format!("{Section}:{Name}"));
			}
		}
	}

	Out.sort();

	Out
}
