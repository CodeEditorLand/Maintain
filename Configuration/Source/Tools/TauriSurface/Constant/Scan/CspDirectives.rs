//! # Tools::TauriSurface::Constant::Scan::CspDirectives: CSP directives recognised by the validator.
//!
//! ## Contract
//!
//! - `Const`: CSP directives recognised by the validator.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// CSP directives recognised by the validator.
pub(in crate::Tools::TauriSurface) const Const: &[&str] = &[
	"base-uri",
	"block-all-mixed-content",
	"child-src",
	"connect-src",
	"default-src",
	"font-src",
	"form-action",
	"frame-ancestors",
	"frame-src",
	"img-src",
	"manifest-src",
	"media-src",
	"navigate-to",
	"object-src",
	"plugin-types",
	"prefetch-src",
	"report-to",
	"report-uri",
	"require-trusted-types-for",
	"sandbox",
	"script-src",
	"script-src-attr",
	"script-src-elem",
	"style-src",
	"style-src-attr",
	"style-src-elem",
	"trusted-types",
	"upgrade-insecure-requests",
	"worker-src",
];
