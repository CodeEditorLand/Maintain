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

pub mod Value;

/// Forbidden package names declared in a `package.json` manifest.
pub fn Fn(Manifest:&str) -> Vec<String> {

	let Ok(Parsed) = Manifest.parse::<serde_json::Value>() else {
		return Vec::new();
	};

	Value::Fn(&Parsed)
}
