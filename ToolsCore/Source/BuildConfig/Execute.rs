//! # ToolsCore::BuildConfig::Execute: one authored constant leaf of the Cargo/Tauri build-configuration checker
//!
//! ## Contract
//!
//! - `Const`: preserves the former `BuildConfig::EXECUTE` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// The Maintain Execute stage source.
pub(super) const Const: &str = crate::TauriConfig::EXECUTE_SOURCE;


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
