//! # Derive::Projection: the implementation projection context
//!
//! ## Contract
//!
//! - Declares the `Projection` child of `Derive` that stays in Maintain:
//!   `Implementation`; it is read from `Derive/Implementation.rs`.
//! - `Channel`, `Command`, `Diff`, `Discard`, `DTO`, `Editor`, `Define`,
//!   `Handler`, `IPC`, `Provider`, `Registration`, `Relay`, `SkyChannel`,
//!   `Stub` and `Table` are self-contained derivation contexts owned by the
//!   `Derive` leaf crate and consumed as `::Derive::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the projection contexts.

#[path = "Implementation.rs"]
pub mod Implementation;
