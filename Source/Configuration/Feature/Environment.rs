//! # Configuration::Feature::Environment: flags as environment variables
//!
//! ## What this is
//!
//! Turns a resolved feature map into `FEATURE_*` environment variables, one
//! per flag, with the name upper-cased and its dashes turned into
//! underscores.
//!
//! ## Why it exists
//!
//! The build reads its feature switches from the environment, so the
//! spelling of a flag as a variable must be decided once. Two verbs that
//! spelled it differently would build two different products.
//!
//! ## What it refuses
//!
//! - A second spelling: the transform is the contract.
//! - A skipped flag: every entry becomes a variable.
//! - A string parse: the value is the boolean's own rendering.
//!
//! Implementation detail: the inline test names are the discovery identity
//! of the case and are not renamed.

use std::collections::HashMap;

/// Turn a resolved feature map into `FEATURE_*` environment variables.
pub fn Fn(Flags:&HashMap<String, bool>) -> HashMap<String, String> {
	let mut Vars:HashMap<String, String> = HashMap::new();

	for (Name, Value) in Flags {
		let Key = format!("FEATURE_{}", Name.to_uppercase().replace("-", "_"));

		Vars.insert(Key, Value.to_string());
	}

	Vars
}

#[cfg(test)]
mod Tests {

	use super::*;

	#[test]
	fn test_features_to_env() {
		let mut Features = HashMap::new();

		Features.insert("tauri_ipc".to_string(), true);

		Features.insert("wind_services".to_string(), false);

		let Environment = Fn(&Features);

		assert_eq!(
			Environment.get("FEATURE_TAURI_IPC"),
			Some(&"true".to_string())
		);

		assert_eq!(
			Environment.get("FEATURE_WIND_SERVICES"),
			Some(&"false".to_string())
		);
	}
}
