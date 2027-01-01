//! # DeriveEditor::Editor::Project::Contract::GeneratorIdentity: The identity of the program that wrote a projection.
//!
//! ## Contract
//!
//! - `ContractGeneratorIdentity`: The identity of the program that wrote a
//!   projection.
//! - `Producer`: the producer program name (`Maintain`), the program that owns
//!   this leaf crate; `Current` names it rather than the library crate.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module
//!   owns the shared contract.

/// The identity of the program that wrote a projection.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ContractGeneratorIdentity {
	/// The producer's crate name.
	pub Name: String,

	/// The producer's crate version.
	pub Version: String,

	/// The producer's build identity: a digest over its own declared inputs.
	///
	/// `unrecorded` is a value, not an absence: a plan that could not name its
	/// generator must not be treated as reusable evidence.
	pub Build: String,
}

/// The producer program that writes projections: the Maintain binary owns
/// this leaf crate, so the identity names the program, not the library.
pub const Producer: &str = "Maintain";

#[path = "GeneratorIdentity/Current.rs"]
pub mod Current;

#[path = "GeneratorIdentity/ImplDefault.rs"]
pub mod ImplDefault;

/// Validates one ContractGeneratorIdentity row: Name is required.
pub fn Validate_ContractGeneratorIdentity(
	Body: &ContractGeneratorIdentity,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorContractGeneratorIdentity: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorContractGeneratorIdentity Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	ContractGeneratorIdentityKind,
	"DeriveEditorContractGeneratorIdentity",
	ContractGeneratorIdentity,
	Columns = ["Name", "Version", "Build"],
	Validate = Validate_ContractGeneratorIdentity
);

/// Canonical Container row for one ContractGeneratorIdentity.
pub type ContractGeneratorIdentityContainer =
	Carrier::Row<ContractGeneratorIdentityKind>;

impl ContractGeneratorIdentity {
	/// Wraps this ContractGeneratorIdentity row as one canonical Container row.
	pub fn As_Container(&self) -> ContractGeneratorIdentityContainer {
		ContractGeneratorIdentityContainer::From_Body(
			format!("DeriveEditorContractGeneratorIdentity:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
