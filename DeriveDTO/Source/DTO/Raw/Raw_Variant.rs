//! # DeriveDTO::DTO::Raw::Raw_Variant: One parsed variant before type resolution.
//!
//! ## Contract
//!
//! - `RawRaw_Variant`: One parsed variant before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed variant before type resolution.
#[derive(Debug, Clone)]
pub struct RawRaw_Variant {
	pub Name: String,

	pub Wire_Name: String,

	pub Aliases: Vec<String>,

	pub Payload: Option<Raw_Type>,
}

/// Validates one RawRaw_Variant row: Name is required.
pub fn Validate_RawRaw_Variant(Body: &RawRaw_Variant) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveDTORawRaw_Variant: Name is required"));
	}

	Ok(())
}

// Canonical DeriveDTORawRaw_Variant Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RawRaw_VariantKind,
	"DeriveDTORawRaw_Variant",
	RawRaw_Variant,
	Columns = ["Name", "Wire_Name", "Aliases", "Payload"],
	Validate = Validate_RawRaw_Variant
);

/// Canonical Container row for one RawRaw_Variant.
pub type RawRaw_VariantContainer = Carrier::Row<RawRaw_VariantKind>;

impl RawRaw_Variant {
	/// Wraps this RawRaw_Variant row as one canonical Container row.
	pub fn As_Container(&self) -> RawRaw_VariantContainer {
		RawRaw_VariantContainer::From_Body(
			format!("DeriveDTORawRaw_Variant:{}", self.Name),
			self.clone(),
		)
	}
}

use crate::DTO::Raw::Raw_Type::RawRaw_Type as Raw_Type;
