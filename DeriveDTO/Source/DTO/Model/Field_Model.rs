//! # DeriveDTO::DTO::Model::Field_Model: One serialized struct field.
//!
//! ## Contract
//!
//! - `ModelField_Model`: One serialized struct field.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Model`; the parent module owns the shared
//!   contract.

/// One serialized struct field.
#[derive(Debug, Clone)]
pub struct ModelField_Model {
	/// The Rust field name.
	pub Rust_Name: String,

	/// The serialized wire name.
	pub Wire_Name: String,

	/// Deserialisation aliases (`#[serde(alias = "...")]`) that are accepted
	/// in addition to the canonical wire name.
	pub Aliases: Vec<String>,

	/// Whether the field is omitted when absent (`skip_serializing_if`).
	pub Optional: bool,

	/// Whether the field serializes as `null` when absent.
	pub Nullable: bool,

	/// Whether the field flattens another struct into this shape.
	pub Flatten: bool,

	/// The resolved TypeScript shape of the field value.
	pub Type: Ts_Shape,
}

/// Validates one ModelField_Model row: Rust_Name is required.
pub fn Validate_ModelField_Model(
	Body: &ModelField_Model,
) -> Result<(), String> {
	if Body.Rust_Name.trim().is_empty() {
		return Err(String::from(
			"DeriveDTOModelField_Model: Rust_Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveDTOModelField_Model Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelField_ModelKind,
	"DeriveDTOModelField_Model",
	ModelField_Model,
	Columns = [
		"Rust_Name",
		"Wire_Name",
		"Aliases",
		"Optional",
		"Nullable",
		"Flatten",
		"Type"
	],
	Validate = Validate_ModelField_Model
);

/// Canonical Container row for one ModelField_Model.
pub type ModelField_ModelContainer = Carrier::Row<ModelField_ModelKind>;

impl ModelField_Model {
	/// Wraps this ModelField_Model row as one canonical Container row.
	pub fn As_Container(&self) -> ModelField_ModelContainer {
		ModelField_ModelContainer::From_Body(
			format!("DeriveDTOModelField_Model:{}", self.Rust_Name),
			self.clone(),
		)
	}
}

use syn::{Type, parse::Parser as _};

use crate::DTO::Model::Ts_Shape::ModelTs_Shape as Ts_Shape;
