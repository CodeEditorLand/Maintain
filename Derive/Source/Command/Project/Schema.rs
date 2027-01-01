//! # Derive::Command::Project::Schema: the record schema these values are written against.
//!
//! ## Contract
//!
//! - `Const`: the record schema string `"Land.Command.Registration/0"` these
//!   values are written against.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Project`; the parent module owns the shared
//!   contract.

/// The record schema these values are written against.
pub const Const: &str = "Land.Command.Registration/0";
