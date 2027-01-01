//! # DeriveEditor::Editor::Project::Model::RecordField: One named value in a record literal.
//!
//! ## Contract
//!
//! - `ModelRecordField`: One named value in a record literal.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns
//!   the shared contract.

/// One named value in a record literal.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ModelRecordField {
	/// The key, in upstream spelling.
	pub Name: String,

	/// The value.
	pub Value: Expression,
}

/// Validates one ModelRecordField row: Name is required.
pub fn Validate_ModelRecordField(
	Body: &ModelRecordField,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorModelRecordField: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorModelRecordField Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelRecordFieldKind,
	"DeriveEditorModelRecordField",
	ModelRecordField,
	Columns = ["Name", "Value"],
	Validate = Validate_ModelRecordField
);

/// Canonical Container row for one ModelRecordField.
pub type ModelRecordFieldContainer = Carrier::Row<ModelRecordFieldKind>;

impl ModelRecordField {
	/// Wraps this ModelRecordField row as one canonical Container row.
	pub fn As_Container(&self) -> ModelRecordFieldContainer {
		ModelRecordFieldContainer::From_Body(
			format!("DeriveEditorModelRecordField:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::Expression::Expression::ExpressionExpression as Expression;
