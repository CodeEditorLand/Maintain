//! # Derive::Handler::Extract::Record: the handler records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Collector`, `Wires`, `WireTable`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Collector;

pub mod Wires;

pub mod WireTable;
