//! # ToolsCore::BuildConfig::Excluded_Watch_Components: one authored constant leaf of the Cargo/Tauri build-configuration checker
//!
//! ## Contract
//!
//! - `Const`: preserves the former `BuildConfig::EXCLUDED_WATCH_COMPONENTS` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Package-root directories whose watches are over-broad metadata,
/// documentation, test, generated/cache or platform payload trees and never
/// a semantic build input.
pub(super) const Const: &[&str] = &[
	".cargo",
	".github",
	".idea",
	".inspections",
	".notes",
	".turbo",
	".vscode",
	"Binary",
	"Candidate",
	"Documentation",
	"Generated",
	"Model",
	"Proposal",
	"Target",
	"Temporary",
	"Test",
	"TypeScript",
	"gen",
	"node_modules",
	"target",
	"tests",
];


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
