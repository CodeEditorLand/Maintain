//! # ToolsCore::BuildConfig::Cache_Source_Violations: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Cache_Source_Violations` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Forbidden non-semantic identity tokens in one cache/generator key source.
pub(super) fn Fn(Relative: &str, Text: &str) -> Vec<String> {
	let Code = Code_Text(Text);

	let mut Out: Vec<String> = Vec::new();

	for (Token, Reason) in [
		("CARGO_PKG_VERSION", "package version in cache identity"),
		(".modified()", "modification time in cache identity"),
		("file_size()", "file size in cache identity"),
		("rerun-if-changed", "build-script watch in cache identity"),
		("Directives.Watch", "build-script watch in cache identity"),
	] {
		if Code.contains(Token) {
			Out.push(format!("{Relative}: {Reason} (`{Token}`)"));
		}
	}

	// Stage::Cache uses Meta.len only for eviction byte accounting, never in a
	// key; every other key source must not read a file size for identity.
	if Relative != "Substrate/Hosted/Source/Stage/Cache.rs"
		&& Code.contains("Meta.len")
	{
		Out.push(format!(
			"{Relative}: file size in cache identity (`Meta.len`)"
		));
	}

	Out
}


use super::Code_Text::Fn as Code_Text;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
