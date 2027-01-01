//! # DeriveDTO::DTO::Raw::Raw_Family: One parsed family before type resolution.
//!
//! ## Contract
//!
//! - `RawRaw_Family`: One parsed family before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed family before type resolution.
#[derive(Debug, Clone)]
pub struct RawRaw_Family {
	pub Name: String,

	pub Outputs: Outputs,

	pub Items: Vec<Raw_Item>,

	pub Imports: BBTreeMap<String, BBTreeMap<String, Vec<String>>>,
}

/// Validates one RawRaw_Family row: Name is required.
pub fn Validate_RawRaw_Family(Body: &RawRaw_Family) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveDTORawRaw_Family: Name is required"));
	}

	Ok(())
}

// Canonical DeriveDTORawRaw_Family Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RawRaw_FamilyKind,
	"DeriveDTORawRaw_Family",
	RawRaw_Family,
	Columns = ["Name", "Outputs", "Items", "Imports"],
	Validate = Validate_RawRaw_Family
);

/// Canonical Container row for one RawRaw_Family.
pub type RawRaw_FamilyContainer = Carrier::Row<RawRaw_FamilyKind>;

impl RawRaw_Family {
	/// Wraps this RawRaw_Family row as one canonical Container row.
	pub fn As_Container(&self) -> RawRaw_FamilyContainer {
		RawRaw_FamilyContainer::From_Body(
			format!("DeriveDTORawRaw_Family:{}", self.Name),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;

use crate::DTO::{
	Manifest::Outputs::ManifestOutputs as Outputs,
	Raw::Raw_Item::RawRaw_Item as Raw_Item,
};
