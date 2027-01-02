//! # Tools::TauriSurface::Constant::Fact::TauriConfigFact: the knowledge store holding the typed `Store::Upstream::TauriConfig` rows.
//!
//! ## Contract
//!
//! - `Const`: The knowledge store holding the typed
//!   `Store::Upstream::TauriConfig` rows.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The knowledge store holding the typed `Store::Upstream::TauriConfig` rows.
pub const Const: &str = Common::Profile::Layout::Build::StoreFile::Const;
