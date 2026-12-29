//! # Derive::Analysis: the track projection context
//!
//! ## Contract
//!
//! - Declares the `Analysis` child of `Derive` that stays in Maintain:
//!   `Track`; it is read from `Derive/Track.rs`.
//! - `Discard`, `Editor`, `Diff` and `Table` are self-contained derivation
//!   contexts owned by the `Derive` leaf crate and consumed as
//!   `::Derive::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the projection contexts.

#[path = "Track.rs"]
pub mod Track;
