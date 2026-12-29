//! # Derive::Relay::Record: the relay method table records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Claim`, `Entry`, `Table`, `Unwrap`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Record/Claim.rs"]
pub mod Claim;

#[path = "Record/Entry.rs"]
pub mod Entry;

#[path = "Record/Table.rs"]
pub mod Table;

#[path = "Record/Unwrap.rs"]
pub mod Unwrap;
