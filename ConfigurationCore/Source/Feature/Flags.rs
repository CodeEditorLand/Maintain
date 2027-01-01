//! # ConfigurationCore::Feature::Flags: Maps a feature map to `FEATURE_*` variables with boolean strings.
//!
//! ## Contract
//!
//! - `Flags::Fn`: Maps a feature map to `FEATURE_*` variables with boolean
//!   strings.
//!
//! ## Limits
//!
//! - One leaf of `ConfigurationCore::Feature`; the parent module owns the shared
//!   contract.

/// Maps a feature map to `FEATURE_*` variables with boolean strings.
pub fn Fn(Flags:&BBTreeMap<String, bool>) -> BBTreeMap<String, String> {

	Flags
		.iter()
		.map(|(Name, Value)| {
			(
				format!("FEATURE_{}", Name.to_uppercase().replace("-", "_")),

				Value.to_string(),
			)
		})
		.collect()
}

/// Proves `Fn` maps each flag to `FEATURE_<NAME>` with its boolean rendering.
#[cfg(test)]
mod Tests {
	/// Asserts `tauri_ipc` and `wind_services` become `FEATURE_TAURI_IPC=true`
	/// and `FEATURE_WIND_SERVICES=false`.
	#[test]
	fn test_features_to_env() {
		let mut Features = BBTreeMap::new();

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

	use bbtree::unsync::BBTreeMap;

	use super::*;
}

use bbtree::unsync::BBTreeMap;
