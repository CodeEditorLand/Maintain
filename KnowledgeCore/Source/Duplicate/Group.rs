//! # Knowledge::Duplicate::Group: one digest claimed by more than one key
//!
//! ## Contract
//!
//! - `DuplicateGroup`: one digest claimed by more than one key: `Digest` and
//!   `Keys`.
//!
//! ## Limits
//!
//! - A plain data shape; `Fn::Fn` fills it.

/// One digest claimed by more than one key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateGroup {
	/// The digest shared by more than one key.
	pub Digest: String,

	/// Every artefact key claiming that digest, sorted.
	pub Keys: Vec<String>,
}

/// Validates one DuplicateGroup row: Digest is required.
pub fn Validate_DuplicateGroup(Body: &DuplicateGroup) -> Result<(), String> {
	if Body.Digest.trim().is_empty() {
		return Err(String::from(
			"KnowledgeCoreDuplicateGroup: Digest is required",
		));
	}

	Ok(())
}

// Canonical KnowledgeCoreDuplicateGroup Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DuplicateGroupKind,
	"KnowledgeCoreDuplicateGroup",
	DuplicateGroup,
	Columns = ["Digest", "Keys"],
	Validate = Validate_DuplicateGroup
);

/// Canonical Container row for one DuplicateGroup.
pub type DuplicateGroupContainer = Carrier::Row<DuplicateGroupKind>;

impl DuplicateGroup {
	/// Wraps this DuplicateGroup row as one canonical Container row.
	pub fn As_Container(&self) -> DuplicateGroupContainer {
		DuplicateGroupContainer::From_Body(
			format!("KnowledgeCoreDuplicateGroup:{}", self.Digest),
			self.clone(),
		)
	}
}
