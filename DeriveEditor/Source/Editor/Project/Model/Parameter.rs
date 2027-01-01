//! # DeriveEditor::Editor::Project::Model::Parameter: One operation parameter.
//!
//! ## Contract
//!
//! - `ModelParameter`: One operation parameter.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns
//!   the shared contract.

/// One operation parameter.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ModelParameter {
	/// The parameter name, in upstream spelling.
	pub Name: String,

	/// The projected type, resolved by `Extract`.
	pub Type: String,

	/// The upstream default, when the parameter has one.
	///
	/// Rust has no default arguments, so the consumer emits the full-arity
	/// function plus one companion that supplies every default at once. A
	/// partial call is not representable, and the producer records that as
	/// an assumption rather than inventing an overload set.
	pub Default: Option<Expression>,

	/// Whether the body writes to it, so the binding must be `mut`.
	///
	/// The consumer never sees the body, so it cannot decide this itself - and
	/// a parameter that is never written must not be declared mutable, which
	/// would be a warning the source does not earn.
	#[serde(default)]
	pub Mutable: bool,
}

/// Validates one ModelParameter row: Name is required.
pub fn Validate_ModelParameter(Body: &ModelParameter) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorModelParameter: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorModelParameter Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelParameterKind,
	"DeriveEditorModelParameter",
	ModelParameter,
	Columns = ["Name", "Type", "Default", "Mutable"],
	Validate = Validate_ModelParameter
);

/// Canonical Container row for one ModelParameter.
pub type ModelParameterContainer = Carrier::Row<ModelParameterKind>;

impl ModelParameter {
	/// Wraps this ModelParameter row as one canonical Container row.
	pub fn As_Container(&self) -> ModelParameterContainer {
		ModelParameterContainer::From_Body(
			format!("DeriveEditorModelParameter:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::{
	Expression::Expression::ExpressionExpression as Expression,
	Model::Type::ProjectModelRow as Type,
};
