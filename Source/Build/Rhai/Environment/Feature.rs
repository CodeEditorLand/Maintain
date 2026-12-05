
//! # Build::Rhai::Environment::Feature: the feature-flag variables
//!
//! ## What this is
//!
//! Turns a feature map into `FEATURE_*` variables, with each name
//! upper-cased and its dashes turned into underscores.
//!
//! ## Why it exists
//!
//! A script returns feature flags as a map, and the build reads them from
//! the environment. One transform means a flag spelled `tauri-ipc` in the
//! script is read as `FEATURE_TAURI_IPC` by the build.
//!
//! ## What it refuses
//!
//! - A second spelling: the transform is the contract.
//! - A skipped flag: every entry becomes a variable.
//! - A string parse: the value is the boolean's own rendering.

use std::collections::HashMap;

/// Turn a feature map into `FEATURE_*` environment variables.
pub fn Fn(Features:&HashMap<String, bool>) -> HashMap<String, String> {
	Features
		.iter()
		.map(|(Name, Value)| {
			let Key =
				format!("FEATURE_{}", Name.to_uppercase().replace('-', "_"));

			(Key, Value.to_string())
		})
		.collect()
}
