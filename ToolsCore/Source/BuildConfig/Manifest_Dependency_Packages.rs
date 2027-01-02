//! # ToolsCore::BuildConfig::Manifest_Dependency_Packages: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Manifest_Dependency_Packages` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Every dependency package name across the manifest's dependency tables.
pub(super) fn Fn(Root: &Path, Member: &str) -> Vec<String> {
	let Some(Manifest) = Member_Manifest(Root, Member) else {
		return Vec::new();
	};

	let mut Out: Vec<String> = Dependencies(&Manifest)
		.into_iter()
		.map(|(Key, Value)| Dependency_Package(&Key, &Value).to_string())
		.collect();

	Out.sort();

	Out.dedup();

	Out
}


use super::Member_Manifest::Fn as Member_Manifest;
use super::Dependencies::Fn as Dependencies;
use super::Dependency_Package::Fn as Dependency_Package;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
