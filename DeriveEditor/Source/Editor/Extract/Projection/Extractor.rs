//! # DeriveEditor::Editor::Extract::Projection::Extractor: The selection pass.
//!
//! ## Contract
//!
//! - `Struct`: The selection pass.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Projection`; the parent module
//!   owns the shared contract.

/// The selection pass.
pub struct ProjectModelRow<'a> {
	/// The class to project.
	pub Type: &'a str,

	/// The types another module already contributed.
	pub Known: &'a [Type],
}

#[path = "Extractor/ImplVisit.rs"]
pub mod ImplVisit;

use crate::Editor::Project::{
	Contract::Projection::ContractProjection,
	Model::Type::ProjectModelRow as Type,
};

/// Extractor selecting one class, enum or service from a source module.
pub type ProjectionExtractor<'a> = ProjectModelRow<'a>;
