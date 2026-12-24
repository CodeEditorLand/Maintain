//! # Derive::Table: one Rust constant table read as data
//!
//! ## Contract
//!
//! - `Schema index`: declares `Array` (the array unwrapper), `Row` (the
//!   string-tuple row reader) and `Str` (the string literal reader); the three
//!   helpers every constant-table extractor shares.
//! - `MUST` the string reader return the literal's value, never its source
//!   spelling (mechanism: `syn::LitStr::value`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Array`, `Row` and `Str` own the
//!   helpers.
//!
//! Schema index: `Table` declares the shared constant-table readers.

#[path = "Table/Array.rs"]
pub mod Array;

#[path = "Table/Row.rs"]
pub mod Row;

#[path = "Table/Str.rs"]
pub mod Str;
