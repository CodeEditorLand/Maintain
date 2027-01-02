//! # ToolsCore::BuildConfig::Member_Manifest: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Member_Manifest` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// One member manifest parsed as TOML.
pub(super) fn Fn(Root: &Path, Member: &str) -> Option<toml::Value> {
	let Text =
		Hosted::Scan::File::Text(&Root.join(Member).join("Cargo.toml")).ok()?;

	toml::from_str(&Text).ok()
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
