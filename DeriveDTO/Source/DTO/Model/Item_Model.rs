//! # DeriveDTO::DTO::Model::Item_Model: One derived Common DTO item.
//!
//! ## Contract
//!
//! - `ModelItem_Model`: One derived Common DTO item.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Model`; the parent module owns the shared
//!   contract.

/// One derived Common DTO item.
#[derive(Debug, Clone)]
pub struct ModelItem_Model {
	/// Owning family.
	pub Family: String,

	/// Qualified path relative to the family DTO root.
	pub Key: String,

	/// Generated TypeScript declaration name.
	pub Name: String,

	/// Struct or enum.
	pub Kind: Item_Kind,

	/// Serialized fields, flatten expanded.
	pub Fields: Vec<Field_Model>,

	/// Enum variants.
	pub Variants: Vec<Variant_Model>,

	/// The inner shape of a `#[serde(transparent)]` wrapper.
	pub Inner: Option<Ts_Shape>,

	/// Whether the enum carries an internal serde tag.
	pub Tagged: bool,
}

/// Validates one ModelItem_Model row: Key is required.
pub fn Validate_ModelItem_Model(Body: &ModelItem_Model) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("DeriveDTOModelItem_Model: Key is required"));
	}

	Ok(())
}

// Canonical DeriveDTOModelItem_Model Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelItem_ModelKind,
	"DeriveDTOModelItem_Model",
	ModelItem_Model,
	Columns = [
		"Family", "Key", "Name", "Kind", "Fields", "Variants", "Inner",
		"Tagged"
	],
	Validate = Validate_ModelItem_Model
);

/// Canonical Container row for one ModelItem_Model.
pub type ModelItem_ModelContainer = Carrier::Row<ModelItem_ModelKind>;

impl ModelItem_Model {
	/// Wraps this ModelItem_Model row as one canonical Container row.
	pub fn As_Container(&self) -> ModelItem_ModelContainer {
		ModelItem_ModelContainer::From_Body(
			format!("DeriveDTOModelItem_Model:{}", self.Key),
			self.clone(),
		)
	}
}

use syn::{Fields, parse::Parser as _};

use crate::DTO::{
	Manifest::Family::ManifestFamilyRow as Family,
	Model::{
		Field_Model::ModelField_Model as Field_Model,
		Item_Kind::ModelItem_Kind as Item_Kind,
		Ts_Shape::ModelTs_Shape as Ts_Shape,
		Variant_Model::ModelVariant_Model as Variant_Model,
	},
};
