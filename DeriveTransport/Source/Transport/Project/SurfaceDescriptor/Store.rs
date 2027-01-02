//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Store: project SurfaceDescriptor rows to Store::Derived rows
//!
//! ## Contract
//!
//! - `DerivedRows`: one Container row per descriptor row plus Summary, the
//!   universal Graph edge rows and GraphSummary.
//! - `TextColumn`, `UnsignedColumn`: typed column builders used by DerivedRows.
//!
//! ## Limits
//!
//! - Projection only; values come from the measured descriptor rows and the
//!   universal SurfaceGraph edges.

#[path = "Store/DerivedRows.rs"]
pub mod DerivedRows;

#[path = "Store/TextColumn.rs"]
mod TextColumn;

#[path = "Store/UnsignedColumn.rs"]
mod UnsignedColumn;
