//! # Knowledge::Store: readers and reconciliation
//!
//! Router for the store children; each child owns its contract. The lower
//! database, export, read-only, record, scope and identity owners live in the
//! `Knowledge` leaf crate (`::Knowledge::<Child>`).

#[path = "Reader.rs"]
pub mod Reader;

#[path = "Reconcile.rs"]
pub mod Reconcile;
