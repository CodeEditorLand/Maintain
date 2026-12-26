//! # Derive::Editor::Extract::Import::Bindings: The binding scan.
//!
//! ## Contract
//!
//! - `Struct`: the binding scan, reporting named, default and namespace imports
//!   of every import declaration in source order.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Import`; the parent module owns the
//!   shared contract.

/// The binding scan.
pub(crate) struct Struct;

#[path = "Bindings/ImplVisit.rs"]
pub mod ImplVisit;
