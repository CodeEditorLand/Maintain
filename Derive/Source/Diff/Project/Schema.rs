//! # Derive::Diff::Project::Schema: the record schema these values are written against.
//!
//! ## Contract
//!
//! - `Const`: the record schema string `"Land.Diff.Realization/0"` these values
//!   are written against.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Project`; the parent module owns the shared
//!   contract.

/// The record schema these values are written against.
pub const Const: &str = "Land.Diff.Realization/0";
