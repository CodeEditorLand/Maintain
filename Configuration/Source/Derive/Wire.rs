//! # Derive::Wire: reverse and transport projection contexts
//!
//! ## Contract
//!
//! - Declares the `Wire` children of `Derive` that stay in Maintain: `Reverse`
//!   and `Transport`; each is read from `Derive/<Child>.rs`.
//! - `Channel`, `SkyChannel` and `Relay` are self-contained derivation
//!   contexts owned by the `Derive` leaf crate and consumed as
//!   `::Derive::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the projection contexts.

#[path = "Reverse.rs"]
pub mod Reverse;

#[path = "Transport.rs"]
pub mod Transport;
