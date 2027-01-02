//! # ToolsCore::BuildConfig::Dependency_Package: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Dependency_Package` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// The package a dependency entry names (its `package` rename or its key).
pub(super) fn Fn<'a>(Key: &'a str, Value: &'a toml::Value) -> &'a str {
	Value.get("package").and_then(|Each| Each.as_str()).unwrap_or(Key)
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
