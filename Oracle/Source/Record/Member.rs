//! # Oracle::Record::Member: one member of a declaration
//!
//! ## Contract
//!
//! - `RecordMember`: one member of a declaration.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

/// One member of a declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecordMember {
	/// The member name.
	pub Name: String,

	/// What kind of member it is.
	pub Kind: MemberKind,

	/// The parameters, empty for a non-callable member.
	pub Parameters: Vec<Parameter>,

	/// The return type, the property type, or the enum initialiser text.
	pub Type: Option<String>,

	/// Whether the member is marked optional.
	pub Optional: bool,

	/// Whether the member is marked static.
	pub Static: bool,

	/// Whether the member is declared here or inherited.
	pub Coverage: Coverage,

	/// The member's source span and digest.
	pub Evidence: Evidence,
}

/// Validates one RecordMember row: Name is required.
pub fn Validate_RecordMember(Body: &RecordMember) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("OracleRecordMember: Name is required"));
	}

	Ok(())
}

// Canonical OracleRecordMember Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordMemberKind,
	"OracleRecordMember",
	RecordMember,
	Columns = [
		"Name",
		"Kind",
		"Parameters",
		"Type",
		"Optional",
		"Static",
		"Coverage",
		"Evidence"
	],
	Validate = Validate_RecordMember
);

/// Canonical Container row for one RecordMember.
pub type RecordMemberContainer = Carrier::Row<RecordMemberKind>;

impl RecordMember {
	/// Wraps this RecordMember row as one canonical Container row.
	pub fn As_Container(&self) -> RecordMemberContainer {
		RecordMemberContainer::From_Body(
			format!("OracleRecordMember:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::Serialize;

use crate::Record::{
	Coverage::RecordCoverageEnum as Coverage,
	Evidence::RecordEvidence as Evidence,
	MemberKind::RecordMemberKind as MemberKind,
	Parameter::RecordParameter as Parameter,
};
