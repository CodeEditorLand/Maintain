//! # CodegenServices::Services::Record::Manifest::Row::Webview: the authored Services webview rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored webview service or webview element
//!   `Services.d.ts` row verbatim; `Manifest::Fn::Fn` assembles every row in
//!   authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `Webview` declares its children and owns no definition of its
//! own.

pub mod CelWebviewElementLike;

pub mod CelWebviewServiceLike;
