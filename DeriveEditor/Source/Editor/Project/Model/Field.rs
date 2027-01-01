//! # DeriveEditor::Editor::Project::Model::Field: One owned field.
//!
//! ## Contract
//!
//! - `ModelField`: One owned field.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns
//!   the shared contract.

/// One owned field.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ModelField {
	/// The field name, in upstream spelling.
	pub Name: String,

	/// The projected type, resolved by `Extract`, never guessed by the
	/// consumer.
	pub Type: String,

	/// Whether the field comes from a superclass.
	///
	/// A subclass's state is flattened into one struct, base fields first,
	/// because that is the order `super(..)` assigns them. The flag is what
	/// lets a reader tell inherited state from declared state without
	/// consulting the base.
	#[serde(default)]
	pub Inherited: bool,
}

/// Validates one ModelField row: Name is required.
pub fn Validate_ModelField(Body: &ModelField) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveEditorModelField: Name is required"));
	}

	Ok(())
}

// Canonical DeriveEditorModelField Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelFieldKind,
	"DeriveEditorModelField",
	ModelField,
	Columns = ["Name", "Type", "Inherited"],
	Validate = Validate_ModelField
);

/// Canonical Container row for one ModelField.
pub type ModelFieldContainer = Carrier::Row<ModelFieldKind>;

impl ModelField {
	/// Wraps this ModelField row as one canonical Container row.
	pub fn As_Container(&self) -> ModelFieldContainer {
		ModelFieldContainer::From_Body(
			format!("DeriveEditorModelField:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::Model::Type::ProjectModelRow as Type;
