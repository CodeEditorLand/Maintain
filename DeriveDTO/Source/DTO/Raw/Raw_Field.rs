//! # DeriveDTO::DTO::Raw::Raw_Field: One parsed field before type resolution.
//!
//! ## Contract
//!
//! - `Struct`: One parsed field before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed field before type resolution.
#[derive(Debug, Clone)]
pub struct Struct {
	pub Name:String,

	pub Wire_Name:String,

	pub Aliases:Vec<String>,

	pub Optional:bool,

	pub Nullable:bool,

	pub Flatten:bool,

	pub Type:Raw_Type,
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

use crate::DTO::Raw::Raw_Type::Enum as Raw_Type;
