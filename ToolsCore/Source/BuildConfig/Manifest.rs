//! # ToolsCore::BuildConfig::Manifest: one authored constant leaf of the Cargo/Tauri build-configuration checker
//!
//! ## Contract
//!
//! - `Const`: preserves the former `BuildConfig::MANIFEST` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// The workspace manifest path.
pub(super) const Const: &str = "Cargo.toml";


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
