//! # Knowledge::Store: reconciliation
//!
//! Router for the store children; each child owns its contract. The lower
//! database, export, read-only, reader, record, scope and identity owners live
//! in the `Knowledge` leaf crate (`::Knowledge::<Child>`).

#[path = "Reconcile.rs"]
pub mod Reconcile;
