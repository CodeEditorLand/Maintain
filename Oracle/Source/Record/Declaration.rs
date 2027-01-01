//! # Oracle::Record::Declaration: one top-level declaration
//!
//! ## Contract
//!
//! - `RecordDeclaration`: one top-level declaration.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

/// One top-level declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecordDeclaration {
	/// What kind of declaration it is.
	pub Kind: Kind,

	/// The declared name.
	pub Name: String,

	/// Direct heritage names, in declaration order.
	pub Heritage: Vec<String>,

	/// The aliased type text, for a type alias. `None` otherwise.
	pub Target: Option<String>,

	/// The members carried by the declaration.
	pub Members: Vec<Member>,

	/// The declaration's source span and digest.
	pub Evidence: Evidence,
}

/// Validates one RecordDeclaration row: Name is required.
pub fn Validate_RecordDeclaration(
	Body: &RecordDeclaration,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("OracleRecordDeclaration: Name is required"));
	}

	Ok(())
}

// Canonical OracleRecordDeclaration Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordDeclarationKind,
	"OracleRecordDeclaration",
	RecordDeclaration,
	Columns = ["Kind", "Name", "Heritage", "Target", "Members", "Evidence"],
	Validate = Validate_RecordDeclaration
);

/// Canonical Container row for one RecordDeclaration.
pub type RecordDeclarationContainer = Carrier::Row<RecordDeclarationKind>;

impl RecordDeclaration {
	/// Wraps this RecordDeclaration row as one canonical Container row.
	pub fn As_Container(&self) -> RecordDeclarationContainer {
		RecordDeclarationContainer::From_Body(
			format!("OracleRecordDeclaration:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::Serialize;

use crate::Record::{
	Evidence::RecordEvidence as Evidence,
	Kind::RecordKindEnum as Kind,
	Member::RecordMember as Member,
};
