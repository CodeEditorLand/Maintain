//! # Derive::Projection: the DTO and implementation projection contexts
//!
//! ## Contract
//!
//! - Declares the `Projection` children of `Derive` that stay in Maintain:
//!   `DTO` and `Implementation`; each is read from `Derive/<Child>.rs`.
//! - `Command`, `Define`, `Handler`, `IPC`, `Provider` and `Registration` are
//!   self-contained derivation contexts owned by the `Derive` leaf crate and
//!   consumed as `::Derive::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the projection contexts.

#[path = "DTO.rs"]
pub mod DTO;

#[path = "Implementation.rs"]
pub mod Implementation;
