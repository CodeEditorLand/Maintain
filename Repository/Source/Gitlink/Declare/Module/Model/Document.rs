//! # Repository::Gitlink::Declare::Module::Model::Document: One `.gitmodules` file: its comments and its sections.

/// One `.gitmodules` file: its comments and its sections.
#[derive(Clone)]
pub struct ModelDocument {
	/// Comment lines before the first section.
	pub Prelude: Vec<String>,

	/// Sections in file order.
	pub Sections: Vec<super::Section::ModelSection>,
}

// Canonical RepositoryModelDocument Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelDocumentKind,
	"RepositoryModelDocument",
	ModelDocument,
	Columns = ["Prelude", "Sections"]
);

/// Canonical Container row for one ModelDocument.
pub type ModelDocumentContainer = Carrier::Row<ModelDocumentKind>;

impl ModelDocument {
	/// Wraps this ModelDocument row as one canonical Container row.
	pub fn As_Container(&self) -> ModelDocumentContainer {
		ModelDocumentContainer::From_Body(
			String::from("RepositoryModelDocument"),
			self.clone(),
		)
	}
}
