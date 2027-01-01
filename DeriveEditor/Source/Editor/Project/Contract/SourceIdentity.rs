//! # DeriveEditor::Editor::Project::Contract::SourceIdentity: The identity of the source text one projection was derived from.
//!
//! ## Contract
//!
//! - `ContractSourceIdentity`: The identity of the source text one projection
//!   was derived from.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module
//!   owns the shared contract.

/// The identity of the source text one projection was derived from.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ContractSourceIdentity {
	/// Repository-relative path, so a reader can go and look.
	pub Path: String,

	/// The upstream revision the text was read at.
	pub Revision: String,

	/// Hex SHA-256 of the exact bytes that were parsed.
	pub Fingerprint: String,

	/// How many bytes those were.
	pub Bytes: usize,

	/// The language the parser was told to expect.
	pub Language: String,

	/// The other modules this projection also carries.
	///
	/// A selected type may name a type from another module - `Range` names
	/// `Position` - and a consumer cannot emit a struct whose field type it
	/// has never seen. Each dependency is recorded with its own path,
	/// revision and fingerprint, so the projection's provenance is the set
	/// of bytes it was built from, not just the primary file.
	#[serde(default)]
	pub Dependency: Vec<ContractSourceIdentity>,
}

/// Validates one ContractSourceIdentity row: Path is required.
pub fn Validate_ContractSourceIdentity(
	Body: &ContractSourceIdentity,
) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorContractSourceIdentity: Path is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorContractSourceIdentity Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	ContractSourceIdentityKind,
	"DeriveEditorContractSourceIdentity",
	ContractSourceIdentity,
	Columns =
		["Path", "Revision", "Fingerprint", "Bytes", "Language", "Dependency"],
	Validate = Validate_ContractSourceIdentity
);

/// Canonical Container row for one ContractSourceIdentity.
pub type ContractSourceIdentityContainer =
	Carrier::Row<ContractSourceIdentityKind>;

impl ContractSourceIdentity {
	/// Wraps this ContractSourceIdentity row as one canonical Container row.
	pub fn As_Container(&self) -> ContractSourceIdentityContainer {
		ContractSourceIdentityContainer::From_Body(
			format!("DeriveEditorContractSourceIdentity:{}", self.Path),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::Contract::Fingerprint::ContractFingerprint as Fingerprint;
