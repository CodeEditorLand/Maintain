//! # DeriveHandler::Handler::Project::Schema: the record schema these values are written against.
//!
//! ## Contract
//!
//! - `Const`: the record schema string `"Land.Handler.Record/0"` these values
//!   are written against.
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Project`; the parent module owns the
//!   shared contract.

/// The record schema these values are written against.
pub const Const: &str = "Land.Handler.Record/0";
