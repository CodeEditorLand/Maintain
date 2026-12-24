//! # Derive::Implementation::Derive: the implementation ledger derivation
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn`, `Write`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Fn;

pub mod Write;
