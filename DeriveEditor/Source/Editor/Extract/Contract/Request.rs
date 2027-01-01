//! # DeriveEditor::Editor::Extract::Contract::Request: What one extraction run is asked for.
//!
//! ## Contract
//!
//! - `Struct`: What one extraction run is asked for.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Contract`; the parent module
//!   owns the shared contract.

/// What one extraction run is asked for.
pub struct ProjectModelRow<'a> {
	/// The exact source text that was read.
	pub Text: &'a str,

	/// The repository-relative path it was read from.
	pub Path: &'a str,

	/// The upstream revision it was read at.
	pub Revision: &'a str,

	/// The class to project.
	pub Type: &'a str,

	/// The types another module already contributed.
	///
	/// A dependency's field list is as real as the selected type's: `Range`
	/// constructs a `Position`, and the arity of that construction is only
	/// checkable if the projection already knows what a `Position` holds.
	pub Known: &'a [Type],
}

use crate::Editor::Project::Model::Type::ProjectModelRow as Type;

/// Request row accepted by one extraction run.
pub type ContractRequestRow<'a> = ProjectModelRow<'a>;
