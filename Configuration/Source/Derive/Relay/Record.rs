//! # Derive::Relay::Record: the relay method table records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Claim`, `Entry`, `Table`, `Unwrap`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Claim;

pub mod Entry;

pub mod Table;

pub mod Unwrap;
