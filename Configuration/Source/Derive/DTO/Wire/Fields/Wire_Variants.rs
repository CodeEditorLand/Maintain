//! # Derive::DTO::Wire::Fields::Wire_Variants: The serialized wire variant names of one item.
//!
//! ## Contract
//!
//! - `Fn`: The serialized wire variant names of one item.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Wire::Fields`; the parent module owns the shared
//!   contract.

/// The serialized wire variant names of one item.
pub fn Fn(Item:&Item_Model) -> Vec<String> {

	Item.Variants.iter().map(|Each| Each.Wire_Name.clone()).collect()
}

use syn::{
	Attribute,
	Fields,
	GenericArgument,
	Item,
	Lit,
	LitStr,
	PathArguments,
	Type,
	parse::Parser as _,
};

use crate::Derive::DTO::Model::Item_Model::Struct as Item_Model;
