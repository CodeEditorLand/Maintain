//! # Tools::TauriSurface::Constant::Source::TauriConfigStore: the Microsoft Store profile config, when present.
//!
//! ## Contract
//!
//! - `Const`: The Microsoft Store profile config, when present.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The Microsoft Store profile config, when present.
pub const Const: &str = ::ToolsCore::TauriConfig::STORE;
