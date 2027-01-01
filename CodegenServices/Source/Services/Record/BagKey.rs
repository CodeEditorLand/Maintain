//! # CodegenServices::Services::Record::BagKey: one key of the `CelServicesProbe` bag
//!
//! ## Contract
//!
//! - `RecordBagKey`: one key of the `CelServicesProbe` bag: its name, exact
//!   TypeScript key text, the Rest fact row behind it and its upstream schema
//!   member name.

/// One key of the `CelServicesProbe` bag.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct RecordBagKey {
	/// The key name as written in the interface.
	pub Name: String,

	/// The exact TypeScript key text, including its leading doc comment.
	pub TS: String,

	/// The Rest fact row behind the key, or null for a purely authored key.
	pub Fact: Option<FactRef>,

	/// The upstream schema member name, or null.
	pub FactMember: Option<String>,
}

/// Validates one RecordBagKey row: Name is required.
pub fn Validate_RecordBagKey(Body: &RecordBagKey) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"CodegenServicesRecordBagKey: Name is required",
		));
	}

	Ok(())
}

// Canonical CodegenServicesRecordBagKey Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordBagKeyKind,
	"CodegenServicesRecordBagKey",
	RecordBagKey,
	Columns = ["Name", "TS", "Fact", "FactMember"],
	Validate = Validate_RecordBagKey
);

/// Canonical Container row for one RecordBagKey.
pub type RecordBagKeyContainer = Carrier::Row<RecordBagKeyKind>;

impl RecordBagKey {
	/// Wraps this RecordBagKey row as one canonical Container row.
	pub fn As_Container(&self) -> RecordBagKeyContainer {
		RecordBagKeyContainer::From_Body(
			format!("CodegenServicesRecordBagKey:{}", self.Name),
			self.clone(),
		)
	}
}

use super::FactRef::RecordFactRef as FactRef;
