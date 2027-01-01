//! # DeriveDTO::DTO::Model::Variant_Model: One enum variant.
//!
//! ## Contract
//!
//! - `ModelVariant_Model`: One enum variant.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Model`; the parent module owns the shared
//!   contract.

/// One enum variant.
#[derive(Debug, Clone)]
pub struct ModelVariant_Model {
	/// The Rust variant name.
	pub Rust_Name: String,

	/// The serialized wire name.
	pub Wire_Name: String,

	/// Deserialisation aliases (`#[serde(alias = "...")]`) accepted in
	/// addition to the canonical wire name.
	pub Aliases: Vec<String>,

	/// The payload shape of a data-carrying variant.
	pub Payload: Option<Ts_Shape>,
}

/// Validates one ModelVariant_Model row: Rust_Name is required.
pub fn Validate_ModelVariant_Model(
	Body: &ModelVariant_Model,
) -> Result<(), String> {
	if Body.Rust_Name.trim().is_empty() {
		return Err(String::from(
			"DeriveDTOModelVariant_Model: Rust_Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveDTOModelVariant_Model Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelVariant_ModelKind,
	"DeriveDTOModelVariant_Model",
	ModelVariant_Model,
	Columns = ["Rust_Name", "Wire_Name", "Aliases", "Payload"],
	Validate = Validate_ModelVariant_Model
);

/// Canonical Container row for one ModelVariant_Model.
pub type ModelVariant_ModelContainer = Carrier::Row<ModelVariant_ModelKind>;

impl ModelVariant_Model {
	/// Wraps this ModelVariant_Model row as one canonical Container row.
	pub fn As_Container(&self) -> ModelVariant_ModelContainer {
		ModelVariant_ModelContainer::From_Body(
			format!("DeriveDTOModelVariant_Model:{}", self.Rust_Name),
			self.clone(),
		)
	}
}

use crate::DTO::Model::Ts_Shape::ModelTs_Shape as Ts_Shape;
