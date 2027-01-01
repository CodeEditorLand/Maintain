//! # DeriveDTO::DTO::Wire::Fields::Wire_Fields: The serialized wire field names of one item.
//!
//! ## Contract
//!
//! - `Fn`: The serialized wire field names of one item.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Wire::Fields`; the parent module owns the shared
//!   contract.

/// The serialized wire field names of one item.
pub fn Fn(Item:&Item_Model) -> Vec<String> {

	Item.Fields.iter().map(|Each| Each.Wire_Name.clone()).collect()
}

use syn::{
	Fields,
	Item,
	parse::Parser as _,
};

use crate::DTO::Model::Item_Model::ModelItem_Model as Item_Model;
