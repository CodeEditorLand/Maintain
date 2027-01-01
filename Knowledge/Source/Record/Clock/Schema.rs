//! # Knowledge::Record::Clock::Schema: the clock record schema name
//!
//! ## Contract
//!
//! - `Const:&str`: the record schema this module writes
//!   (`Land.Knowledge.Clock/0`).
//!
//! ## Limits
//!
//! - A constant; `Knowledge::Round` writes it.

/// The record schema this module writes.
pub const Const: &str = "Land.Knowledge.Clock/0";
