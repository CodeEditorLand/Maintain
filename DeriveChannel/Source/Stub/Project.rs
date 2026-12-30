//! # DeriveChannel::Stub::Project: the stub row record
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Channel.Stub/0"` these values
//!   are written against.
//! - Declares the record child `Row`.
//!
//! ## Limits
//!
//! - Does not read or parse the table; `Extract` owns the parse.
//! - Does not validate that `Methods` is a JSON object; the consumer's hydrator
//!   owns that.

#[path = "Project/Row.rs"]
pub mod Row;

/// The record schema these values are written against.
pub const Schema:&str = "Land.Channel.Stub/0";
