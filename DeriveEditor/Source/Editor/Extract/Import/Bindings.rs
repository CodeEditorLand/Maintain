//! # DeriveEditor::Editor::Extract::Import::Bindings: The binding scan.
//!
//! ## Contract
//!
//! - `ImportBindings`: the binding scan, reporting named, default and namespace imports
//!   of every import declaration in source order.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module owns the
//!   shared contract.

/// The binding scan.
pub struct ImportBindings;

#[path = "Bindings/ImplVisit.rs"]
pub mod ImplVisit;
