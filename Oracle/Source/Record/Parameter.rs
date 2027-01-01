//! # Oracle::Record::Parameter: one parameter of a declared callable
//!
//! ## Contract
//!
//! - `RecordParameter`: one parameter of a declared callable.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

/// One parameter of a declared callable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecordParameter {
	/// The parameter name, or its source text for a non-identifier pattern.
	pub Name: String,

	/// The declared type text, or `None` when unannotated.
	pub Type: Option<String>,

	/// Whether the parameter is marked optional.
	pub Optional: bool,

	/// Whether this is the rest parameter.
	pub Rest: bool,

	/// The default-value text, or `None` when absent.
	pub Default: Option<String>,
}

/// Validates one RecordParameter row: Name is required.
pub fn Validate_RecordParameter(Body: &RecordParameter) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("OracleRecordParameter: Name is required"));
	}

	Ok(())
}

// Canonical OracleRecordParameter Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordParameterKind,
	"OracleRecordParameter",
	RecordParameter,
	Columns = ["Name", "Type", "Optional", "Rest", "Default"],
	Validate = Validate_RecordParameter
);

/// Canonical Container row for one RecordParameter.
pub type RecordParameterContainer = Carrier::Row<RecordParameterKind>;

impl RecordParameter {
	/// Wraps this RecordParameter row as one canonical Container row.
	pub fn As_Container(&self) -> RecordParameterContainer {
		RecordParameterContainer::From_Body(
			format!("OracleRecordParameter:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::Serialize;
