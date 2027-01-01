//! # DeriveReverse::Reverse::Project::Protocol::Shape: one selected `ExtHost*` interface shape row
//!
//! ## Contract
//!
//! - `ProtocolShapeRow`: one `ExtHost*` interface of the ext-host protocol
//!   module with its unique `$` method names in deterministic order.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Protocol`; the parent module
//!   owns the shared contract.

/// One selected `ExtHost*` interface shape row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolShapeRow {
	/// The interface name (`ExtHostXShape`).
	pub Name: String,

	/// The unique `$`-prefixed member names declared on the interface.
	pub Methods: Vec<String>,
}

/// Validates one ProtocolShapeRow row: Name is required.
pub fn Validate_ProtocolShapeRow(
	Body: &ProtocolShapeRow,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveReverseProtocolShapeRow: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveReverseProtocolShapeRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProtocolShapeRowKind,
	"DeriveReverseProtocolShapeRow",
	ProtocolShapeRow,
	Columns = ["Name", "Methods"],
	Validate = Validate_ProtocolShapeRow
);

/// Canonical Container row for one ProtocolShapeRow.
pub type ProtocolShapeRowContainer = Carrier::Row<ProtocolShapeRowKind>;

impl ProtocolShapeRow {
	/// Wraps this ProtocolShapeRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProtocolShapeRowContainer {
		ProtocolShapeRowContainer::From_Body(
			format!("DeriveReverseProtocolShapeRow:{}", self.Name),
			self.clone(),
		)
	}
}
