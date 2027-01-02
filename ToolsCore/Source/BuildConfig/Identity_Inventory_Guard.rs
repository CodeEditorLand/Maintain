//! # ToolsCore::BuildConfig::Identity_Inventory_Guard: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Identity_Inventory_Guard` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Static guard for the Identity semantic inventory filter: the inventory
/// must filter root entries and exclude `.git/index`, and the snapshot must
/// hash only the same semantic entries.
pub(super) fn Fn(Root: &Path) -> (bool, String) {
	let Read = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Inventory/Read.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let Snapshot = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Snapshot/Read.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let mut Missing: Vec<&str> = Vec::new();

	if !Read.contains("fn Semantic_Entry") {
		Missing.push("Inventory::Read Semantic_Entry");
	}

	if !Read.contains("EXCLUDED_DIRECTORIES") {
		Missing.push("Inventory::Read excluded directories");
	}

	if !Read.contains("\".git\"") {
		Missing.push("Inventory::Read .git exclusion");
	}

	if Read.contains("\"HEAD\", \"refs\", \"packed-refs\", \"index\"") {
		Missing.push("Inventory::Read must not record .git/index");
	}

	if !Snapshot.contains("fn In_Inventory") {
		Missing.push("Snapshot::Read semantic filter");
	}

	(
		Missing.is_empty(),
		match Missing.is_empty() {
			true => String::new(),

			false => format!("missing: {}", Missing.join(", ")),
		},
	)
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
