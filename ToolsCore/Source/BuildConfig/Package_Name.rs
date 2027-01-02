//! # ToolsCore::BuildConfig::Package_Name: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Package_Name` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// The package name a member manifest declares.
pub(super) fn Fn(Manifest: &toml::Value) -> Option<String> {
	Manifest
		.get("package")
		.and_then(|Each| Each.get("name"))
		.and_then(|Each| Each.as_str())
		.map(String::from)
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
