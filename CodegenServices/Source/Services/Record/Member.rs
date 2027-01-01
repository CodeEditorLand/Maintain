//! # CodegenServices::Services::Record::Member: one member of an interface row
//!
//! ## Contract
//!
//! - `RecordMember`: one member of an interface row: its exact TypeScript
//!   member text and its upstream schema member name, when one exists.

/// One member of an interface row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct RecordMember {
	/// The exact TypeScript member text, including its leading doc comment.
	pub TS: String,

	/// The upstream schema member name, or null when the schema has no row.
	pub FactMember: Option<String>,
}

/// Validates one RecordMember row: TS is required.
pub fn Validate_RecordMember(Body: &RecordMember) -> Result<(), String> {
	if Body.TS.trim().is_empty() {
		return Err(String::from(
			"CodegenServicesRecordMember: TS is required",
		));
	}

	Ok(())
}

// Canonical CodegenServicesRecordMember Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordMemberKind,
	"CodegenServicesRecordMember",
	RecordMember,
	Columns = ["TS", "FactMember"],
	Validate = Validate_RecordMember
);

/// Canonical Container row for one RecordMember.
pub type RecordMemberContainer = Carrier::Row<RecordMemberKind>;

impl RecordMember {
	/// Wraps this RecordMember row as one canonical Container row.
	pub fn As_Container(&self) -> RecordMemberContainer {
		RecordMemberContainer::From_Body(
			format!("CodegenServicesRecordMember:{}", self.TS),
			self.clone(),
		)
	}
}
