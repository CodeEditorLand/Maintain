//! # DeriveDTO::DTO::Wire::Fields::Rust_Variants: The declared Rust variant names of one item.
//!
//! ## Contract
//!
//! - `Fn`: The declared Rust variant names of one item.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Wire::Fields`; the parent module owns the shared
//!   contract.

/// The declared Rust variant names of one item.
pub fn Fn(Item:&Item_Model) -> Vec<String> {
	Item.Variants.iter().map(|Each| Each.Rust_Name.clone()).collect()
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

use crate::DTO::Model::Item_Model::Struct as Item_Model;
