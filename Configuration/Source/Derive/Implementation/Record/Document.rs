//! # Derive::Implementation::Record::Document: the implementation ledger document records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Ledger`, `ModuleTree`, `Source`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Ledger;

pub mod ModuleTree;

pub mod Source;
