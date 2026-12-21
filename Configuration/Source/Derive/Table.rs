//! # Derive::Table: one Rust constant table read as data
//!
//! ## Contract
//!
//! - `Schema index`: declares `Array` (the array unwrapper) and `Str` (the
//!   string literal reader); the two helpers every constant-table extractor
//!   shares.
//! - `MUST` the string reader return the literal's value, never its source
//!   spelling (mechanism: `syn::LitStr::value`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Array` and `Str` own the
//!   helpers.
//!
//! Schema index: `Table` declares the shared constant-table readers.

pub mod Array;

pub mod Str;
