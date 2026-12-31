//! # Receipt::Schema: the schema this module writes
//!
//! ## Contract
//!
//! - `Const:&str`: the schema identifier `Land.Receipt/0`.
//!
//! ## Limits
//!
//! - A constant; `Write::Fn` and `Observe::Fn` write it and `Show::Fn` checks
//!   it.

/// The schema this module writes.
pub const Const: &str = "Land.Receipt/0";
