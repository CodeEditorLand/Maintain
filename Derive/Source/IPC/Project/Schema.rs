//! # Derive::IPC::Project::Schema: the record schema these values are written against.
//!
//! ## Contract
//!
//! - `Const`: the record schema string `"Land.Protocol.Operation/0"` these
//!   values are written against.
//!
//! ## Limits
//!
//! - One leaf of `Derive::IPC::Project`; the parent module owns the shared
//!   contract.

/// The record schema these values are written against.
pub const Const: &str = "Land.Protocol.Operation/0";
