//! # Derive::Implementation::Table: the implementation table parsers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Claims`, `Table`, `Wires`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Claims;

pub mod Table;

pub mod Wires;
