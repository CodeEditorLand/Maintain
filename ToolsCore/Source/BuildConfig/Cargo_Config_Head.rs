//! # ToolsCore::BuildConfig::Cargo_Config_Head: one authored constant leaf of the Cargo/Tauri build-configuration checker
//!
//! ## Contract
//!
//! - `Const`: preserves the former `BuildConfig::CARGO_CONFIG_HEAD` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// The TemplateCore CargoConfig head source path.
pub(super) const Const: &str =
	"Element/Maintain/TemplateCore/Source/CargoConfig/Head.toml";


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
