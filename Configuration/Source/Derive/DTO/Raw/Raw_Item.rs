//! # Derive::DTO::Raw::Raw_Item: One parsed item before type resolution.
//!
//! ## Contract
//!
//! - `Struct`: One parsed item before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Raw`; the parent module owns the shared contract.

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

use crate::Derive::DTO::Manifest::Family::Struct as Family;

use crate::Derive::DTO::Model::Item_Kind::Enum as Item_Kind;

use crate::Derive::DTO::Raw::Raw_Field::Struct as Raw_Field;

use crate::Derive::DTO::Raw::Raw_Variant::Struct as Raw_Variant;

/// One parsed item before type resolution.
#[derive(Debug, Clone)]
pub(crate) struct Struct {
	pub(crate) Family:String,

	pub(crate) Key:String,

	pub(crate) Module:Vec<String>,

	pub(crate) Name:String,

	pub(crate) Kind:Item_Kind,

	pub(crate) Fields:Vec<Raw_Field>,

	pub(crate) Variants:Vec<Raw_Variant>,

	pub(crate) Transparent:bool,

	pub(crate) Tagged:bool,
}
