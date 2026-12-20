//! # Configuration::Feature: one declared feature flag
//!
//! ## Contract
//!
//! - `Struct`: one declared feature flag: `Description`, `Default` and
//!   `DependsOn`, all optional.
//! - `Fn(Flags) -> HashMap<String, String>`: turns each resolved flag into a
//!   `FEATURE_<NAME>` variable, where `NAME` is the flag name upper-cased with
//!   `-` replaced by `_`, and the value is `bool::to_string()`.
//! - `MUST` every entry of `Flags` become one variable (mechanism: `for` over
//!   the map).
//! - `MUST` pin the serde keys to the shipped spellings `description`,
//!   `default` and `depends_on` (mechanism: `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not resolve `Default`: `Configuration::Profile::Feature::Fn` does.
//! - Does not traverse `DependsOn`: this declares the edge, not its order.
//! - Does not validate a flag name or detect two names that collide after the
//!   transform.
//!
//! Test harness: the inline `Tests` module holds the discovery identity
//! `test_features_to_env` and is not renamed.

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

/// Maps a feature map to `FEATURE_*` variables with boolean strings.
pub fn Fn(Flags:&HashMap<String, bool>) -> HashMap<String, String> {

	let mut Vars:HashMap<String, String> = HashMap::new();

	for (Name, Value) in Flags {
		let Key = format!("FEATURE_{}", Name.to_uppercase().replace("-", "_"));

		Vars.insert(Key, Value.to_string());
	}

	Vars
}

/// Proves `Fn` maps each flag to `FEATURE_<NAME>` with its boolean rendering.
#[cfg(test)]
mod Tests {
	use super::*;

	/// Asserts `tauri_ipc` and `wind_services` become `FEATURE_TAURI_IPC=true`
	/// and `FEATURE_WIND_SERVICES=false`.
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
