//! # Derive::Editor::Extract::Import::Imports: The import scan.
//!
//! ## Contract
//!
//! - `Struct`: The import scan.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Extract::Import`; the parent module owns the
//!   shared contract.

/// The import scan.
pub(crate) struct Struct;

#[path = "Imports/ImplVisit.rs"]
pub mod ImplVisit;
