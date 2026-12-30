//! # DeriveHandler::Handler: one IPC handler symbol and its wire name
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the module reader) and `Project` (the
//!   record and the wire name it carries) and `Override` (the explicit
//!   module-to-wire pins for ARRT handlers no vocabulary or channel owns).
//! - `MUST` the handler symbol be read from the Rust syntax, never from a regex
//!   over the file text (mechanism: `syn::visit::Visit` over `syn::ItemFn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the record; `Override` owns the fallback ledger.
//!
//! Schema index: `Handler` declares the extraction and its record.

#[path = "Handler/Extract.rs"]
pub mod Extract;

#[path = "Handler/Override.rs"]
pub mod Override;

#[path = "Handler/Project.rs"]
pub mod Project;
