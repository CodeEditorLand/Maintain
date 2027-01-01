//! # Derive::IPC::Project::Parameter: one argument, in the source's own words
//!
//! ## Contract
//!
//! - `Parameter`: one argument's `Index`, its `Type` as the annotation writes
//!   it, and whether the call must supply it (`Required`).
//! - `MUST` keep the annotation text verbatim and the argument position in
//!   `Index` (mechanism: `String` and `u32` fields).
//!
//! ## Limits
//!
//! - Does not record a default value; `Required` reflects only the source's
//!   optional marker.
//! - Does not record a parameter name.

/// One parameter of a protocol operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectParameter {
	/// Its position in the argument list.
	pub Index: u32,

	/// Its type, exactly as the annotation writes it.
	pub Type: String,

	/// Whether the caller must supply it.
	pub Required: bool,
}

/// Validates one ProjectParameter row: Type is required.
pub fn Validate_ProjectParameter(
	Body: &ProjectParameter,
) -> Result<(), String> {
	if Body.Type.trim().is_empty() {
		return Err(String::from("DeriveProjectParameter: Type is required"));
	}

	Ok(())
}

// Canonical DeriveProjectParameter Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectParameterKind,
	"DeriveProjectParameter",
	ProjectParameter,
	Columns = ["Index", "Type", "Required"],
	Validate = Validate_ProjectParameter
);

/// Canonical Container row for one ProjectParameter.
pub type ProjectParameterContainer = Carrier::Row<ProjectParameterKind>;

impl ProjectParameter {
	/// Wraps this ProjectParameter row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectParameterContainer {
		ProjectParameterContainer::From_Body(
			format!("DeriveProjectParameter:{}", self.Type),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
