//! # Derive::Implementation::Record: the implementation ledger records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Document`, `State`, `Table`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Record/Document.rs"]
pub mod Document;

#[path = "Record/State.rs"]
pub mod State;

#[path = "Record/Table.rs"]
pub mod Table;
