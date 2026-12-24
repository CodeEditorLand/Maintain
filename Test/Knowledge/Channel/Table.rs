//! # Test::Knowledge::Channel::Table: Table cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Alias_Parity`, `Table`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Table/Alias_Parity.rs"]
pub mod Alias_Parity;

#[path = "Table/Table.rs"]
pub mod Table;
