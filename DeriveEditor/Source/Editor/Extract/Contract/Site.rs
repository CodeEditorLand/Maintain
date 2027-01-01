//! # DeriveEditor::Editor::Extract::Contract::Site: Where a projected type sits, which is what decides its numeric domain.
//!
//! ## Contract
//!
//! - `ContractSite`: Where a projected type sits, which is what decides its numeric
//!   domain.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Contract`; the parent module owns
//!   the shared contract.

/// Where a projected type sits, which is what decides its numeric domain.
#[derive(Clone, Copy)]
pub enum ContractSite {

	/// A stored field.
	Field,

	/// An operation parameter.
	Parameter,

	/// An operation's result.
	Return,
}

use crate::Editor::Project::Model::{
	Field::ModelField as Field,
	Parameter::ModelParameter as Parameter,
};
