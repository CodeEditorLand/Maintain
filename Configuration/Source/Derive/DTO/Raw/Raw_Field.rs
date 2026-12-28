//! # Derive::DTO::Raw::Raw_Field: One parsed field before type resolution.
//!
//! ## Contract
//!
//! - `Struct`: One parsed field before type resolution.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Raw`; the parent module owns the shared
//!   contract.

/// One parsed field before type resolution.
#[derive(Debug, Clone)]
pub(crate) struct Struct {

	pub(crate) Name:String,

	pub(crate) Wire_Name:String,

	pub(crate) Aliases:Vec<String>,

	pub(crate) Optional:bool,

	pub(crate) Nullable:bool,

	pub(crate) Flatten:bool,

	pub(crate) Type:Raw_Type,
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

use crate::Derive::DTO::Raw::Raw_Type::Enum as Raw_Type;
