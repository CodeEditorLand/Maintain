//! # ToolsCore::BuildConfig::Cargo_Config_Tail: one authored constant leaf of the Cargo/Tauri build-configuration checker
//!
//! ## Contract
//!
//! - `Const`: preserves the former `BuildConfig::CARGO_CONFIG_TAIL` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// The TemplateCore CargoConfig tail source path.
pub(super) const Const: &str =
	"Element/Maintain/TemplateCore/Source/CargoConfig/Tail.toml";


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
