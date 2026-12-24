//! # Derive::Implementation::Record: the implementation ledger records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Document`, `State`, `Table`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Document;

pub mod State;

pub mod Table;
