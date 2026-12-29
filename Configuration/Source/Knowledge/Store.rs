//! # Knowledge::Store: database, records, readers and reconciliation
//!
//! Router for the store children; each child owns its contract.

#[path = "Identity.rs"]
pub mod Identity;

#[path = "Reader.rs"]
pub mod Reader;

#[path = "Reconcile.rs"]
pub mod Reconcile;
