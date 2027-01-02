//! # Tools::TauriSurface::Constant::Scan::CorePlugins: core plugin names that carry the `core:` permission prefix.
//!
//! ## Contract
//!
//! - `Const`: Core plugin names that carry the `core:` permission prefix.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Core plugin names that carry the `core:` permission prefix.
pub(in crate::Tools::TauriSurface) const Const: &[&str] = &[
	"app",
	"event",
	"image",
	"menu",
	"path",
	"resources",
	"tray",
	"webview",
	"window",
];
