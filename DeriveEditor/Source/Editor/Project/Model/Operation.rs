//! # DeriveEditor::Editor::Project::Model::Operation: One member of the selected type.
//!
//! ## Contract
//!
//! - `ModelOperationRow`: One member of the selected type.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns
//!   the shared contract.

/// One member of the selected type.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ModelOperationRow {
	/// The member name, in upstream spelling.
	pub Name: String,

	/// Where the member sits in its source.
	pub Span: Span,

	/// Whether the consumer emits it as an associated function or a
	/// method.
	pub Kind: OperationKind,

	/// The parameters, in source order.
	pub Parameter: Vec<Parameter>,

	/// The projected return type.
	pub Return: String,

	/// The lowered body, or `None` when `Unsupported` says why not.
	pub Body: Option<Vec<Instruction>>,

	/// The operation's type parameters, in source order.
	///
	/// The source states them and states no bounds, so the consumer emits them
	/// and invents nothing. A name here is a name the consumer may spell as a
	/// Rust generic.
	#[serde(default)]
	pub TypeParameter: Vec<String>,

	/// The base type this operation is inherited from, when it is.
	///
	/// An inherited instance operation is not copied: the consumer emits one
	/// forwarding function that builds the base value from the flattened
	/// fields and calls the base's own realisation. A copy would duplicate
	/// behaviour and let the two drift.
	#[serde(default)]
	pub Delegate: Option<String>,

	/// Why this member was not lowered. Never set beside a body.
	pub Unsupported: Option<String>,
}

/// Validates one ModelOperationRow row: Name is required.
pub fn Validate_ModelOperationRow(
	Body: &ModelOperationRow,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorModelOperationRow: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorModelOperationRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelOperationRowKind,
	"DeriveEditorModelOperationRow",
	ModelOperationRow,
	Columns = [
		"Name",
		"Span",
		"Kind",
		"Parameter",
		"Return",
		"Body",
		"TypeParameter",
		"Delegate",
		"Unsupported"
	],
	Validate = Validate_ModelOperationRow
);

/// Canonical Container row for one ModelOperationRow.
pub type ModelOperationRowContainer = Carrier::Row<ModelOperationRowKind>;

impl ModelOperationRow {
	/// Wraps this ModelOperationRow row as one canonical Container row.
	pub fn As_Container(&self) -> ModelOperationRowContainer {
		ModelOperationRowContainer::From_Body(
			format!("DeriveEditorModelOperationRow:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::{
	Contract::Span::ContractSpan as Span,
	Expression::Instruction::ExpressionInstruction as Instruction,
	Model::{
		OperationKind::ModelOperationKind as OperationKind,
		Parameter::ModelParameter as Parameter,
	},
};
