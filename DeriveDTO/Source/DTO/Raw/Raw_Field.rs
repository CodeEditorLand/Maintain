//! # DeriveDTO::DTO::Raw::Raw_Field: One parsed field before type resolution.
//!
//! ## Contract
//!
//! - `RawRaw_Field`: One parsed field before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed field before type resolution.
#[derive(Debug, Clone)]
pub struct RawRaw_Field {
	pub Name: String,

	pub Wire_Name: String,

	pub Aliases: Vec<String>,

	pub Optional: bool,

	pub Nullable: bool,

	pub Flatten: bool,

	pub Type: Raw_Type,
}

/// Validates one RawRaw_Field row: Name is required.
pub fn Validate_RawRaw_Field(Body: &RawRaw_Field) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveDTORawRaw_Field: Name is required"));
	}

	Ok(())
}

// Canonical DeriveDTORawRaw_Field Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RawRaw_FieldKind,
	"DeriveDTORawRaw_Field",
	RawRaw_Field,
	Columns = [
		"Name",
		"Wire_Name",
		"Aliases",
		"Optional",
		"Nullable",
		"Flatten",
		"Type"
	],
	Validate = Validate_RawRaw_Field
);

/// Canonical Container row for one RawRaw_Field.
pub type RawRaw_FieldContainer = Carrier::Row<RawRaw_FieldKind>;

impl RawRaw_Field {
	/// Wraps this RawRaw_Field row as one canonical Container row.
	pub fn As_Container(&self) -> RawRaw_FieldContainer {
		RawRaw_FieldContainer::From_Body(
			format!("DeriveDTORawRaw_Field:{}", self.Name),
			self.clone(),
		)
	}
}

use syn::{Type, parse::Parser as _};

use crate::DTO::Raw::Raw_Type::RawRaw_Type as Raw_Type;
