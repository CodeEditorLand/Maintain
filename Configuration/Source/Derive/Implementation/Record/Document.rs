//! # Derive::Implementation::Record::Document: the implementation ledger document records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Ledger`, `ModuleTree`, `Source`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Document/Ledger.rs"]
pub mod Ledger;

#[path = "Document/ModuleTree.rs"]
pub mod ModuleTree;

#[path = "Document/Source.rs"]
pub mod Source;
