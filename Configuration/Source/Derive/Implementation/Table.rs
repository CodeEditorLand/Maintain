//! # Derive::Implementation::Table: the implementation table parsers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Claims`, `Table`, `Wires`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Table/Claims.rs"]
pub mod Claims;

#[path = "Table/Table.rs"]
pub mod Table;

#[path = "Table/Wires.rs"]
pub mod Wires;
