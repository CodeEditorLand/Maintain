//! # CodegenServices::Services::Record::FactRef: one reference to a Rest fact row
//!
//! ## Contract
//!
//! - `RecordFactRef`: one reference to a Rest fact row: its table, ID, symbol,
//!   module, line and `SourceSHA256`.

/// One reference to a Rest fact row.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct RecordFactRef {
	/// `services` or `schemas`.
	pub Table: String,

	/// The typed fact row ID in the `services` or `schemas` table of
	/// `Target/Knowledge.redb`.
	pub ID: String,

	/// The service symbol for a `services` row; empty for a schema row.
	pub Symbol: String,

	/// The tree-relative module that declares the row.
	pub Module: String,

	/// The declaration line, as recorded by Rest.
	pub Line: Option<u32>,

	/// The SHA-256 of the declaring file.
	#[serde(rename = "SourceSHA256")]
	pub SourceSHA256: String,
}

/// Validates one RecordFactRef row: ID is required.
pub fn Validate_RecordFactRef(Body: &RecordFactRef) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from(
			"CodegenServicesRecordFactRef: ID is required",
		));
	}

	Ok(())
}

// Canonical CodegenServicesRecordFactRef Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordFactRefKind,
	"CodegenServicesRecordFactRef",
	RecordFactRef,
	Columns = ["Table", "ID", "Symbol", "Module", "Line", "SourceSHA256"],
	Validate = Validate_RecordFactRef
);

/// Canonical Container row for one RecordFactRef.
pub type RecordFactRefContainer = Carrier::Row<RecordFactRefKind>;

impl RecordFactRef {
	/// Wraps this RecordFactRef row as one canonical Container row.
	pub fn As_Container(&self) -> RecordFactRefContainer {
		RecordFactRefContainer::From_Body(
			format!("CodegenServicesRecordFactRef:{}", self.ID),
			self.clone(),
		)
	}
}
