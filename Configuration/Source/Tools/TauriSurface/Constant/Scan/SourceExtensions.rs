//! # Tools::TauriSurface::Constant::Scan::SourceExtensions: authored source extensions scanned for webview plugin usage.
//!
//! ## Contract
//!
//! - `Const`: Authored source extensions scanned for webview plugin usage.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Authored source extensions scanned for webview plugin usage.
pub(in crate::Tools::TauriSurface) const Const: &[&str] =
	&["ts", "tsx", "cts", "js", "mjs", "cjs", "astro", "html", "vue", "svelte"];
