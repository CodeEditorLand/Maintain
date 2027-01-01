//! # DeriveDTO::DTO::Raw::Raw_Item: One parsed item before type resolution.
//!
//! ## Contract
//!
//! - `RawRaw_Item`: One parsed item before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed item before type resolution.
#[derive(Debug, Clone)]
pub struct RawRaw_Item {
	pub Family: String,

	pub Key: String,

	pub Module: Vec<String>,

	pub Name: String,

	pub Kind: Item_Kind,

	pub Fields: Vec<Raw_Field>,

	pub Variants: Vec<Raw_Variant>,

	pub Transparent: bool,

	pub Tagged: bool,
}

/// Validates one RawRaw_Item row: Key is required.
pub fn Validate_RawRaw_Item(Body: &RawRaw_Item) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("DeriveDTORawRaw_Item: Key is required"));
	}

	Ok(())
}

// Canonical DeriveDTORawRaw_Item Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RawRaw_ItemKind,
	"DeriveDTORawRaw_Item",
	RawRaw_Item,
	Columns = [
		"Family",
		"Key",
		"Module",
		"Name",
		"Kind",
		"Fields",
		"Variants",
		"Transparent",
		"Tagged"
	],
	Validate = Validate_RawRaw_Item
);

/// Canonical Container row for one RawRaw_Item.
pub type RawRaw_ItemContainer = Carrier::Row<RawRaw_ItemKind>;

impl RawRaw_Item {
	/// Wraps this RawRaw_Item row as one canonical Container row.
	pub fn As_Container(&self) -> RawRaw_ItemContainer {
		RawRaw_ItemContainer::From_Body(
			format!("DeriveDTORawRaw_Item:{}", self.Key),
			self.clone(),
		)
	}
}

use syn::{Fields, parse::Parser as _};

use crate::DTO::{
	Manifest::Family::ManifestFamilyRow as Family,
	Model::Item_Kind::ModelItem_Kind as Item_Kind,
	Raw::{
		Raw_Field::RawRaw_Field as Raw_Field,
		Raw_Variant::RawRaw_Variant as Raw_Variant,
	},
};
