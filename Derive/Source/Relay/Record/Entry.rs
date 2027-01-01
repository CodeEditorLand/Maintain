//! # Derive::Relay::Record::Entry: One table row in declaration order.
//!
//! ## Contract
//!
//! - `RecordEntryRow`: One table row in declaration order.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record`; the parent module owns the shared
//!   contract.

/// One table row in declaration order.
#[derive(Clone)]
pub struct RecordEntryRow {
	/// The exact object key, `<Shape>/$<method>`.
	pub Key: String,

	/// The shape part of the key.
	pub Shape: String,

	/// The method part of the key, including its leading `$`.
	pub Method: String,

	/// The Mountain wire method name the key maps to.
	pub Wire: String,
}

/// Validates one RecordEntryRow row: Key is required.
pub fn Validate_RecordEntryRow(Body: &RecordEntryRow) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("DeriveRecordEntryRow: Key is required"));
	}

	Ok(())
}

// Canonical DeriveRecordEntryRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordEntryRowKind,
	"DeriveRecordEntryRow",
	RecordEntryRow,
	Columns = ["Key", "Shape", "Method", "Wire"],
	Validate = Validate_RecordEntryRow
);

/// Canonical Container row for one RecordEntryRow.
pub type RecordEntryRowContainer = Carrier::Row<RecordEntryRowKind>;

impl RecordEntryRow {
	/// Wraps this RecordEntryRow row as one canonical Container row.
	pub fn As_Container(&self) -> RecordEntryRowContainer {
		RecordEntryRowContainer::From_Body(
			format!("DeriveRecordEntryRow:{}", self.Key),
			self.clone(),
		)
	}
}
