//! # DeriveDTO::DTO::Model::Project: The derived Common DTO project.
//!
//! ## Contract
//!
//! - `ModelProject`: The derived Common DTO project.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Model`; the parent module owns the shared
//!   contract.

/// The derived Common DTO project.
#[derive(Debug, Clone)]
pub struct ModelProject {
	/// Families in manifest order.
	pub Families: Vec<Family_Model>,

	/// The Mountain classification.
	pub Classification: Classification,
}

// Canonical DeriveDTOModelProject Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelProjectKind,
	"DeriveDTOModelProject",
	ModelProject,
	Columns = ["Families", "Classification"]
);

/// Canonical Container row for one ModelProject.
pub type ModelProjectContainer = Carrier::Row<ModelProjectKind>;

impl ModelProject {
	/// Wraps this ModelProject row as one canonical Container row.
	pub fn As_Container(&self) -> ModelProjectContainer {
		ModelProjectContainer::From_Body(
			String::from("DeriveDTOModelProject"),
			self.clone(),
		)
	}
}

use crate::DTO::{
	Manifest::Classification::ManifestClassification as Classification,
	Model::Family_Model::ModelFamily_Model as Family_Model,
};
