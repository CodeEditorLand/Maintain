//! # DeriveHandler::Handler: one IPC handler symbol and its wire name
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the module reader) and `Project` (the
//!   record and the wire name it carries); ARRT module-to-wire pins are derived
//!   from the Mountain dispatcher by `Extract::Record::Dispatch`.
//! - `MUST` the handler symbol be read from the Rust syntax, never from a regex
//!   over the file text (mechanism: `syn::visit::Visit` over `syn::ItemFn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the record; `Extract::Record::Dispatch` owns the derived
//!   Common Descriptor handler-target pins and helper classification.
//!
//! Schema index: `Handler` declares the extraction and its record.

#[path = "Handler/Extract.rs"]
pub mod Extract;

#[path = "Handler/Project.rs"]
pub mod Project;
