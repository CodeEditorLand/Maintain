//! # DeriveDiscard::Discard: intentional null acknowledgements and their reasons
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Discard.Record/0"` these values
//!   are written against.
//! - `Schema index`: declares `Extract` (the module reader) and `Project` (the
//!   record and its schema).
//! - `MUST` the acknowledgement call sites be read from the Rust syntax, never
//!   from a regex over the file text (mechanism: `syn::visit::Visit` and the
//!   macro token scan).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the record.
//!
//! Schema index: `Discard` declares the extraction and its record.

#[path = "Discard/Extract.rs"]
pub mod Extract;

#[path = "Discard/Project.rs"]
pub mod Project;

/// The record schema these values are written against.
pub const Schema: &str = "Land.Discard.Record/0";
