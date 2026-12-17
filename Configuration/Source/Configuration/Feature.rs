//! # Configuration::Feature: one declared feature flag
//!
//! ## What this is
//!
//! The description of a feature, its default value, and the features it
//! depends on, plus `Fn` turning a resolved feature map into `FEATURE_*`
//! environment variables (name upper-cased, dashes turned into underscores).
//!
//! ## Why it exists
//!
//! A profile turns features on and off by name, and a name with no
//! declaration has no default. Declaring each flag once means the resolver
//! can answer for every flag a profile mentions. The build reads its feature
//! switches from the environment, so the spelling of a flag as a variable
//! must be decided once.
//!
//! ## What it refuses
//!
//! - A flag without a default: `None` resolves to off.
//! - A derived key: every field pins the shipped spelling, including
//!   `depends_on`.
//! - A dependency order: this declares the edge, not the traversal.
//! - A second spelling of a flag variable: the transform is the contract.
//! - A skipped flag: every entry becomes a variable.
//! - A string parse: the value is the boolean's own rendering.

use std::collections::HashMap;

use serde::Deserialize;

/// One declared feature flag.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The prose that describes the feature.
	#[serde(rename = "description")]
	pub Description:Option<String>,

	/// The value the feature takes when a profile does not state one.
	#[serde(rename = "default")]
	pub Default:Option<bool>,

	/// The features this one requires.
	#[serde(rename = "depends_on")]
	pub DependsOn:Option<Vec<String>>,
}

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
