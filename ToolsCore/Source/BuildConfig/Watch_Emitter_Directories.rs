//! # ToolsCore::BuildConfig::Watch_Emitter_Directories: one authored constant leaf of the Cargo/Tauri build-configuration checker
//!
//! ## Contract
//!
//! - `Const`: preserves the former `BuildConfig::WATCH_EMITTER_DIRECTORIES` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Emitter directories that run inside a build script and must obey the same
/// existing-path and semantic-watch rules as the build scripts themselves.
pub(super) const Const: &[&str] = &[
	"Substrate/Compositional/Source/Environment",
	"Substrate/Constructive/Source/Emit",
	"Substrate/Constructive/Source/Registry",
	"Substrate/Factory/Source/Build",
];


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
