//! # Implementation::Table: the implementation table parsers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Table`, `Wires`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Table/Table.rs"]
pub mod Table;

#[path = "Table/Wires.rs"]
pub mod Wires;
