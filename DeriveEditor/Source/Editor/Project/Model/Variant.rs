//! # DeriveEditor::Editor::Project::Model::Variant: One enum variant.
//!
//! ## Contract
//!
//! - `ModelVariant`: One enum variant.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns
//!   the shared contract.

/// One enum variant.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ModelVariant {
	/// The variant name.
	pub Name: String,

	/// The discriminant the source states, in the source's own numbering.
	///
	/// Kept as written rather than renumbered from zero: `MarkerSeverity`
	/// declares 1, 2, 4 and 8, and those numbers cross a wire. Compacting them
	/// would change what every existing message means.
	///
	/// A string enum has no discriminant, so this is zero and `Text` carries
	/// the value the source states instead.
	#[serde(default)]
	pub Value: i64,

	/// The text, when the source states a string value.
	#[serde(default)]
	pub Text: Option<String>,
}

/// Validates one ModelVariant row: Name is required.
pub fn Validate_ModelVariant(Body: &ModelVariant) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveEditorModelVariant: Name is required"));
	}

	Ok(())
}

// Canonical DeriveEditorModelVariant Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelVariantKind,
	"DeriveEditorModelVariant",
	ModelVariant,
	Columns = ["Name", "Value", "Text"],
	Validate = Validate_ModelVariant
);

/// Canonical Container row for one ModelVariant.
pub type ModelVariantContainer = Carrier::Row<ModelVariantKind>;

impl ModelVariant {
	/// Wraps this ModelVariant row as one canonical Container row.
	pub fn As_Container(&self) -> ModelVariantContainer {
		ModelVariantContainer::From_Body(
			format!("DeriveEditorModelVariant:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
