//! # Derive::Discard::Project: the discard record and its schema
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Discard.Record/0"` these values
//!   are written against.
//! - Declares the record child `Record`.
//!
//! ## Limits
//!
//! - Does not read or parse a module; `Extract` owns the parse.
//! - Does not prove an acknowledgement's reason is semantically true; the row
//!   records the literal text at the call site only.

pub mod Record;

/// The record schema these values are written against.
pub const Schema:&str = "Land.Discard.Record/0";
