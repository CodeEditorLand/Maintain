//! # Repository::Gitlink::Declare::Module::Model::Section: One `[submodule "..."]` section, its own comments and the keys it carries.

/// One `[submodule "..."]` section, its own comments and the keys it carries.
#[derive(Clone)]
pub struct ModelSection {
	/// The submodule name from the section header.
	pub Name: String,

	/// Comment lines attached to this section.
	pub Comments: Vec<String>,

	/// The `key = value` pairs in file order.
	pub Keys: Vec<(String, String)>,
}

/// Validates one ModelSection row: Name is required.
pub fn Validate_ModelSection(Body: &ModelSection) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("RepositoryModelSection: Name is required"));
	}

	Ok(())
}

// Canonical RepositoryModelSection Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelSectionKind,
	"RepositoryModelSection",
	ModelSection,
	Columns = ["Name", "Comments", "Keys"],
	Validate = Validate_ModelSection
);

/// Canonical Container row for one ModelSection.
pub type ModelSectionContainer = Carrier::Row<ModelSectionKind>;

impl ModelSection {
	/// Wraps this ModelSection row as one canonical Container row.
	pub fn As_Container(&self) -> ModelSectionContainer {
		ModelSectionContainer::From_Body(
			format!("RepositoryModelSection:{}", self.Name),
			self.clone(),
		)
	}
}
