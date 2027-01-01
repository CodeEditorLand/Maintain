//! # Knowledge::Record::Artefact::Schema: the artefact record schema name
//!
//! ## Contract
//!
//! - `Const:&str`: the record schema this module writes
//!   (`Land.Knowledge.Artefact/0`).
//!
//! ## Limits
//!
//! - A constant; `Ask::Row` and `Publish::Fn` write it.

/// The record schema this module writes.
pub const Const: &str = "Land.Knowledge.Artefact/0";
