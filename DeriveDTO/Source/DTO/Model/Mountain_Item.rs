//! # DeriveDTO::DTO::Model::Mountain_Item: One mapped Mountain serde item with its Rust and wire names.
//!
//! ## Contract
//!
//! - `ModelMountain_Item`: One mapped Mountain serde item with its Rust and
//!   wire names.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Model`; the parent module owns the shared
//!   contract.

/// One mapped Mountain serde item with its Rust and wire names.
#[derive(Debug, Clone)]
pub struct ModelMountain_Item {
	/// `ModelMountain_Item` or `Enum`.
	pub Kind: Item_Kind,

	/// Declared Rust field names (skipped fields excluded).
	pub Rust_Fields: Vec<String>,

	/// Serialized wire field names.
	pub Wire_Fields: Vec<String>,

	/// Declared Rust variant names (skipped variants excluded).
	pub Rust_Variants: Vec<String>,

	/// Serialized wire variant names.
	pub Wire_Variants: Vec<String>,
}

// Canonical DeriveDTOModelMountain_Item Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelMountain_ItemKind,
	"DeriveDTOModelMountain_Item",
	ModelMountain_Item,
	Columns = [
		"Kind",
		"Rust_Fields",
		"Wire_Fields",
		"Rust_Variants",
		"Wire_Variants"
	]
);

/// Canonical Container row for one ModelMountain_Item.
pub type ModelMountain_ItemContainer = Carrier::Row<ModelMountain_ItemKind>;

impl ModelMountain_Item {
	/// Wraps this ModelMountain_Item row as one canonical Container row.
	pub fn As_Container(&self) -> ModelMountain_ItemContainer {
		ModelMountain_ItemContainer::From_Body(
			String::from("DeriveDTOModelMountain_Item"),
			self.clone(),
		)
	}
}

use crate::DTO::{
	Model::Item_Kind::ModelItem_Kind as Item_Kind,
	Wire::Fields::{
		Rust_Fields::Fn as Rust_Fields,
		Rust_Variants::Fn as Rust_Variants,
		Wire_Fields::Fn as Wire_Fields,
		Wire_Variants::Fn as Wire_Variants,
	},
};
