//! # Derive::DTO::Raw::Raw_Field: One parsed field before type resolution.
//!
//! ## Contract
//!
//! - `Struct`: One parsed field before type resolution.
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

use crate::Derive::DTO::Raw::Raw_Type::Enum as Raw_Type;

/// One parsed field before type resolution.
#[derive(Debug, Clone)]
pub(crate) struct Struct {
	Name:String,

	Wire_Name:String,

	Optional:bool,

	Nullable:bool,

	Flatten:bool,

	Type:Raw_Type,
}
