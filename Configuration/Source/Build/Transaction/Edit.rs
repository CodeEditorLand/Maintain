//! # Build::Transaction::Edit: the three configuration editors
//!
//! ## Contract
//!
//! - Declares one writer per configuration format: `JSON` for the Tauri
//!   JSON/JSON5 document, `TOML` for `Cargo.toml`, and `Plist` for
//!   `Info.plist`.
//! - `MUST` each editor return `false` when nothing changed and write only on a
//!   change.
//! - `MUST` the document keys each editor touches keep their shipped spelling.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index; the three editors
//!   own parsing and writing.
//!
//! Schema index: `Edit` declares the three configuration editors.

pub mod JSON;

pub mod Plist;

pub mod TOML;
