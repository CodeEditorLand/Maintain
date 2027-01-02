//! # ToolsCore::BuildConfig::Tauri_Config: one authored constant leaf of the Cargo/Tauri build-configuration checker
//!
//! ## Contract
//!
//! - `Const`: preserves the former `BuildConfig::TAURI_CONFIG` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// The tracked Tauri config path.
pub(super) const Const: &str = crate::TauriConfig::BASE;


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
