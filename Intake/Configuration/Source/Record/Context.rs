//! # Intake::Record::Context: the build identity a record is scoped to
//!
//! ## Contract
//!
//! - `RecordContextRow`: the Element package name, host triple, target triple,
//!   Cargo profile and sorted enabled features; `Cargo` reads them from Cargo's
//!   environment.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

pub mod Cargo;

/// The build identity a record is scoped to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordContextRow {
	/// The Element package name.
	pub Element: String,

	/// The host triple the build runs on.
	pub Host: String,

	/// The target triple the build produces for.
	pub Target: String,

	/// The Cargo profile (`debug` or `release`).
	pub Profile: String,

	/// Enabled Cargo features, sorted, so the identity is order-independent.
	pub Features: Vec<String>,
}

/// Validates one RecordContextRow row: Target is required.
pub fn Validate_RecordContextRow(
	Body: &RecordContextRow,
) -> Result<(), String> {
	if Body.Target.trim().is_empty() {
		return Err(String::from("IntakeRecordContextRow: Target is required"));
	}

	Ok(())
}

// Canonical IntakeRecordContextRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordContextRowKind,
	"IntakeRecordContextRow",
	RecordContextRow,
	Columns = ["Element", "Host", "Target", "Profile", "Features"],
	Validate = Validate_RecordContextRow
);

/// Canonical Container row for one RecordContextRow.
pub type RecordContextRowContainer = Carrier::Row<RecordContextRowKind>;

impl RecordContextRow {
	/// Wraps this RecordContextRow row as one canonical Container row.
	pub fn As_Container(&self) -> RecordContextRowContainer {
		RecordContextRowContainer::From_Body(
			format!("IntakeRecordContextRow:{}", self.Target),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
