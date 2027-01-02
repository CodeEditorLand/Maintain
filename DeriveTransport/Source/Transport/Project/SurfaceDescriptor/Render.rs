//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Render: typed Rust and TypeScript SurfaceDescriptor projection renderers
//!
//! ## Contract
//!
//! - `Rust`: render the typed Rust projection from the descriptor rows and
//!   append the universal Graph edges.
//! - `TypeScript`: render the typed TypeScript projection from the same rows
//!   and append the universal Graph edges.
//! - `ColumnNames`: the stable typed projection column order.
//! - `Field`: one typed projection field of a descriptor row.
//! - `ColumnIdentifier`: the packed-column identifier of one column name.
//!
//! ## Limits
//!
//! - Deterministic emission only; the emitted item names and literals are the
//!   renderer contract and stay byte-identical.

#[path = "Render/Rust.rs"]
pub mod Rust;

#[path = "Render/TypeScript.rs"]
pub mod TypeScript;

#[path = "Render/ColumnIdentifier.rs"]
mod ColumnIdentifier;

#[path = "Render/ColumnNames.rs"]
mod ColumnNames;

#[path = "Render/Field.rs"]
mod Field;
