//! # ToolsCore::BuildConfig::Override: one authored constant leaf of the Cargo/Tauri build-configuration checker
//!
//! ## Contract
//!
//! - `Const`: preserves the former `BuildConfig::OVERRIDE` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// The Maintain Tauri config override source.
pub(super) const Const: &str = crate::TauriConfig::OVERRIDE_SOURCE;


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
