//! # DeriveEditor::Editor::Extract::Import::Exports: The export scan.
//!
//! ## Contract
//!
//! - `ImportExports`: the export scan, reporting the exported class and enum names,
//!   the default export's class or enum name, and the named and star re-exports
//!   of one module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module owns the
//!   shared contract.

/// The export scan.
pub struct ImportExports;

#[path = "Exports/ImplVisit.rs"]
pub mod ImplVisit;
