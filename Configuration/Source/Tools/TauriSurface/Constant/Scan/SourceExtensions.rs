//! # Tools::TauriSurface::Constant::Scan::SourceExtensions: authored source extensions scanned for webview plugin usage.
//!
//! ## Contract
//!
//! - `Const`: Authored source extensions scanned for webview plugin usage, read
//!   from the shared `Hosted::Scan::Policies::Extension_Policy::Webview_Source`
//!   policy (bare extensions for `ScanOptionsRow::Extensions`).
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract. The policy is shared with the Hosted scan owner; the webview
//!   purpose and its skip-directory list stay with this surface.

/// Authored source extensions scanned for webview plugin usage.
pub(in crate::Tools::TauriSurface) const Const: &[&str] =
	Hosted::Scan::Policies::Extension_Policy::Webview_Source.Extensions();
