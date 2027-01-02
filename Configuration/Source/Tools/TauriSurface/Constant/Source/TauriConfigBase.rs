//! # Tools::TauriSurface::Constant::Source::TauriConfigBase: the tracked base Tauri config.
//!
//! ## Contract
//!
//! - `Const`: The tracked base Tauri config.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The tracked base Tauri config.
pub const Const: &str = ::ToolsCore::TauriConfig::BASE;
