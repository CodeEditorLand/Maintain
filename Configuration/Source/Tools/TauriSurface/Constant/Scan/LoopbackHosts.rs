//! # Tools::TauriSurface::Constant::Scan::LoopbackHosts: loopback hosts accepted in capability remote URL patterns.
//!
//! ## Contract
//!
//! - `Const`: Loopback hosts accepted in capability remote URL patterns.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Loopback hosts accepted in capability remote URL patterns.
pub(in crate::Tools::TauriSurface) const Const: &[&str] =
	&["localhost", "127.0.0.1", "[::1]"];
