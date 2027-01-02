//! # Tools::TauriSurface::Constant::Source::TauriConfigProd: the release profile config, when present.
//!
//! ## Contract
//!
//! - `Const`: The release profile config, when present.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The release profile config, when present.
pub const Const: &str = ::ToolsCore::TauriConfig::PROD;
