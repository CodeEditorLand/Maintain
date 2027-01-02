//! # Repository::Gitlink::Declare::Module::Model::Outcome: what one `.gitmodules` file's pass produced before anything is printed or written

/// What one `.gitmodules` file's pass produced before anything is printed or
/// written.
#[derive(Clone)]
pub struct ModelOutcomeRow {
	/// The `.gitmodules` path.
	pub File: PathBuf,

	/// Paths of sections added by `Reconcile`.
	pub Found: Vec<String>,

	/// Warnings produced by `Reconcile`.
	pub Warnings: Vec<String>,

	/// The canonical rendering.
	pub Rendered: String,

	/// The file's original content.
	pub Held: String,
}

/// Validates one ModelOutcomeRow row: Rendered is required.
pub fn Validate_ModelOutcomeRow(Body: &ModelOutcomeRow) -> Result<(), String> {
	if Body.Rendered.trim().is_empty() {
		return Err(String::from(
			"RepositoryModelOutcomeRow: Rendered is required",
		));
	}

	Ok(())
}

// Canonical RepositoryModelOutcomeRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelOutcomeRowKind,
	"RepositoryModelOutcomeRow",
	ModelOutcomeRow,
	Columns = ["File", "Found", "Warnings", "Rendered", "Held"],
	Validate = Validate_ModelOutcomeRow
);

/// Canonical Container row for one ModelOutcomeRow.
pub type ModelOutcomeRowContainer = Carrier::Row<ModelOutcomeRowKind>;

impl ModelOutcomeRow {
	/// Wraps this ModelOutcomeRow row as one canonical Container row.
	pub fn As_Container(&self) -> ModelOutcomeRowContainer {
		ModelOutcomeRowContainer::From_Body(
			format!("RepositoryModelOutcomeRow:{}", self.Rendered),
			self.clone(),
		)
	}
}

use std::path::PathBuf;
