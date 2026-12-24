//! # Codegen::Output::Tier::Features: the comma-joined Cargo features
//!
//! ## Contract
//!
//! - `Fn(Environment:&BBTreeMap<String, String>) -> String`: the comma-joined
//!   Cargo features the resolved tier environment selects.
//!
//! ## Limits
//!
//! - Reads only `CargoFeatures`; an empty mapping returns an empty string.

/// The comma-joined Cargo features the resolved tier environment selects.
pub fn Fn(
	Environment:&bbtree::unsync::BBTreeMap<String, String>,
) -> String {
	let mut Out:Vec<&str> = Vec::new();

	for (Key, Value, Feature) in super::CargoFeatures::Const {
		if Environment.get(*Key).map(|Each| Each.as_str()) == Some(*Value) {
			Out.push(Feature);
		}
	}

	Out.join(",")
}
