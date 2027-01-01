//! # DeriveDTO::DTO::Model::Family_Model: One derived Common DTO family.
//!
//! ## Contract
//!
//! - `ModelFamily_Model`: One derived Common DTO family.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Model`; the parent module owns the shared
//!   contract.

/// One derived Common DTO family.
#[derive(Debug, Clone)]
pub struct ModelFamily_Model {
	/// Family module name.
	pub Name: String,

	/// The Sky and Mountain output paths.
	pub Outputs: Outputs,

	/// The family items in declaration order.
	pub Items: Vec<Item_Model>,

	/// Cross-family TypeScript imports: `(family, name)`.
	pub Imports: Vec<(String, String)>,
}

/// Validates one ModelFamily_Model row: Name is required.
pub fn Validate_ModelFamily_Model(
	Body: &ModelFamily_Model,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveDTOModelFamily_Model: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveDTOModelFamily_Model Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelFamily_ModelKind,
	"DeriveDTOModelFamily_Model",
	ModelFamily_Model,
	Columns = ["Name", "Outputs", "Items", "Imports"],
	Validate = Validate_ModelFamily_Model
);

/// Canonical Container row for one ModelFamily_Model.
pub type ModelFamily_ModelContainer = Carrier::Row<ModelFamily_ModelKind>;

impl ModelFamily_Model {
	/// Wraps this ModelFamily_Model row as one canonical Container row.
	pub fn As_Container(&self) -> ModelFamily_ModelContainer {
		ModelFamily_ModelContainer::From_Body(
			format!("DeriveDTOModelFamily_Model:{}", self.Name),
			self.clone(),
		)
	}
}

use crate::DTO::{
	Manifest::Outputs::ManifestOutputs as Outputs,
	Model::Item_Model::ModelItem_Model as Item_Model,
};
