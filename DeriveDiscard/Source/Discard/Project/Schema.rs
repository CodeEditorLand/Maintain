//! # DeriveDiscard::Discard::Project::Schema: the record schema these values are written against.
//!
//! ## Contract
//!
//! - `Const`: the record schema string `"Land.Discard.Record/0"` these values
//!   are written against.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDiscard::Discard::Project`; the parent module owns the
//!   shared contract.

/// The record schema these values are written against.
pub const Const: &str = "Land.Discard.Record/0";
