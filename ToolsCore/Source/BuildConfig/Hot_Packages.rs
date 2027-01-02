//! # ToolsCore::BuildConfig::Hot_Packages: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Hot_Packages` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// `[profile.dev.package.<hot>]` keys in the root Cargo config other than `*`.
pub(super) fn Fn(CargoConfig: &toml::Value) -> Vec<String> {
	let mut Out: Vec<String> = CargoConfig
		.get("profile")
		.and_then(|Each| Each.get("dev"))
		.and_then(|Each| Each.get("package"))
		.and_then(|Each| Each.as_table())
		.map(|Packages| {
			Packages
				.keys()
				.filter(|Each| Each.as_str() != "*")
				.cloned()
				.collect()
		})
		.unwrap_or_default();

	Out.sort();

	Out
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
