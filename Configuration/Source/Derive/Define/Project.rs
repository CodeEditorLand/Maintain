//! # Derive::Define::Project: the define row record
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Build.Define/0"` these values
//!   are written against.
//! - Declares the record child `Row`.
//!
//! ## Limits
//!
//! - Does not read or parse the table; `Extract` owns the parse.
//! - Does not interpret `Kind`; the closed union lives in the consumer mirror.

pub mod Row;

/// The record schema these values are written against.
pub const Schema:&str = "Land.Build.Define/0";
