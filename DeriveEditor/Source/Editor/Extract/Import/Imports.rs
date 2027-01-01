//! # DeriveEditor::Editor::Extract::Import::Imports: The import scan.
//!
//! ## Contract
//!
//! - `ImportImports`: The import scan.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module owns the
//!   shared contract.

/// The import scan.
pub struct ImportImports;

#[path = "Imports/ImplVisit.rs"]
pub mod ImplVisit;
