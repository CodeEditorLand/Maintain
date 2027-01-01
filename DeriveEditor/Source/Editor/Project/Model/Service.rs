//! # DeriveEditor::Editor::Project::Model::Service: One service identity.
//!
//! ## Contract
//!
//! - `ModelService`: One service identity.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns
//!   the shared contract.

/// One service identity.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ModelService {
	/// The exported name, e.g. `ICommandService`.
	pub Name: String,

	/// The identity string, e.g. `commandService`.
	///
	/// This is the value that crosses the dependency graph, so it is kept
	/// exactly as written.
	pub Identity: String,

	/// The contract the decorator was parameterised with, e.g.
	/// `ICommandService`.
	pub Contract: String,
}

/// Validates one ModelService row: Name is required.
pub fn Validate_ModelService(Body: &ModelService) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveEditorModelService: Name is required"));
	}

	Ok(())
}

// Canonical DeriveEditorModelService Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelServiceKind,
	"DeriveEditorModelService",
	ModelService,
	Columns = ["Name", "Identity", "Contract"],
	Validate = Validate_ModelService
);

/// Canonical Container row for one ModelService.
pub type ModelServiceContainer = Carrier::Row<ModelServiceKind>;

impl ModelService {
	/// Wraps this ModelService row as one canonical Container row.
	pub fn As_Container(&self) -> ModelServiceContainer {
		ModelServiceContainer::From_Body(
			format!("DeriveEditorModelService:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
