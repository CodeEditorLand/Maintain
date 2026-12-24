//! # Derive::Analysis: discard, editor, diff, table and track projection contexts
//!
//! ## Contract
//!
//! - Declares the `Analysis` children of `Derive`: `Discard`, `Editor`,
//!   `Diff`, `Table` and `Track`; each is read from `Derive/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the projection contexts.

#[path = "Discard.rs"]
pub mod Discard;

#[path = "Editor.rs"]
pub mod Editor;

#[path = "Diff.rs"]
pub mod Diff;

#[path = "Table.rs"]
pub mod Table;

#[path = "Track.rs"]
pub mod Track;
