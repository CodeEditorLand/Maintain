//! # Plan::Schema: the schema this module writes
//!
//! ## Contract
//!
//! - `Const:&str`: the schema this module writes (`Land.Plan/0`).
//!
//! ## Limits
//!
//! - A constant; `Write::Fn` writes it and `Check::Fn` checks it.

/// The schema this module writes.
pub const Const: &str = "Land.Plan/0";
