//! # CodegenServices::Services::Record::Derived: the derivation of a row with no single upstream interface
//!
//! ## Contract
//!
//! - `RecordDerived`: the fact rows a derived row comes from and why the shape
//!   is authored rather than a direct subset.

/// The derivation of a row with no single upstream interface.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct RecordDerived {
	/// The fact rows the shape is derived from.
	pub From: Vec<FactRef>,

	/// Why the shape is authored rather than a direct subset.
	pub Why: String,
}

/// Validates one RecordDerived row: Why is required.
pub fn Validate_RecordDerived(Body: &RecordDerived) -> Result<(), String> {
	if Body.Why.trim().is_empty() {
		return Err(String::from(
			"CodegenServicesRecordDerived: Why is required",
		));
	}

	Ok(())
}

// Canonical CodegenServicesRecordDerived Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordDerivedKind,
	"CodegenServicesRecordDerived",
	RecordDerived,
	Columns = ["From", "Why"],
	Validate = Validate_RecordDerived
);

/// Canonical Container row for one RecordDerived.
pub type RecordDerivedContainer = Carrier::Row<RecordDerivedKind>;

impl RecordDerived {
	/// Wraps this RecordDerived row as one canonical Container row.
	pub fn As_Container(&self) -> RecordDerivedContainer {
		RecordDerivedContainer::From_Body(
			format!("CodegenServicesRecordDerived:{}", self.Why),
			self.clone(),
		)
	}
}

use super::FactRef::RecordFactRef as FactRef;
