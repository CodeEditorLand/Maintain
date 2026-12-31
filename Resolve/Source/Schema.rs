//! # Resolve::Schema: the fact schema this query reads
//!
//! ## Contract
//!
//! - `Const:&str`: the fact schema this query reads (`Land.Fact.Services/0`).
//!
//! ## Limits
//!
//! - A constant; `Load::Fn` checks it.

/// The fact schema this query reads.
pub const Const: &str = "Land.Fact.Services/0";
