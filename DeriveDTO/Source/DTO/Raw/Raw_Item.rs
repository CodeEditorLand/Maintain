//! # DeriveDTO::DTO::Raw::Raw_Item: One parsed item before type resolution.
//!
//! ## Contract
//!
//! - `Struct`: One parsed item before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed item before type resolution.
#[derive(Debug, Clone)]
pub struct Struct {
	pub Family:String,

	pub Key:String,

	pub Module:Vec<String>,

	pub Name:String,

	pub Kind:Item_Kind,

	pub Fields:Vec<Raw_Field>,

	pub Variants:Vec<Raw_Variant>,

	pub Transparent:bool,

	pub Tagged:bool,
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

use crate::DTO::{
	Manifest::Family::Struct as Family,
	Model::Item_Kind::Enum as Item_Kind,
	Raw::{Raw_Field::Struct as Raw_Field, Raw_Variant::Struct as Raw_Variant},
};
