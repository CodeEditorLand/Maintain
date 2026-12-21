//! # Derive::Handler: one IPC handler symbol and its wire name
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the module reader) and `Project` (the
//!   record and the wire name it carries).
//! - `MUST` the handler symbol be read from the Rust syntax, never from a regex
//!   over the file text (mechanism: `syn::visit::Visit` over `syn::ItemFn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the record.
//!
//! Schema index: `Handler` declares the extraction and its record.

pub mod Extract;

pub mod Project;
