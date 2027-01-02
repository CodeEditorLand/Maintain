//! # Tools::TauriSurface::Constant::Scan::SkipDirectories: directories skipped while scanning authored webview sources.
//!
//! ## Contract
//!
//! - `Const`: Directories skipped while scanning authored webview sources.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Directories skipped while scanning authored webview sources.
pub(in crate::Tools::TauriSurface) const Const: &[&str] = &[
	"Generated",
	"Test",
	"Tests",
	"Target",
	"node_modules",
	"Documentation",
	".git",
	"__snapshots__",
];
