//! # Tools::TauriSurface::Constant::Source::PluginPermissions: the vendored Tauri plugin roots.
//!
//! ## Contract
//!
//! - `Const`: The vendored Tauri plugin roots.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The vendored Tauri plugin roots.
pub const Const: &str = "Dependency/Tauri/Dependency/PluginsWorkspace/plugins";
