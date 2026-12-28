//! # Derive::DTO::Raw::Wire_Pair::ImplParse: `syn::parse::Parse for Wire_Pair` implementation
//!
//! ## Contract
//!
//! - `impl `syn::parse::Parse for Wire_Pair``: `syn::parse::Parse for
//!   Wire_Pair` implementation
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Raw::Wire_Pair`; the parent module owns the
//!   shared contract.

impl syn::parse::Parse for Struct {

	fn parse(Input:syn::parse::ParseStream) -> syn::Result<Self> {
		Ok(Self {
			Variant:Input.parse()?,

			Arrow:Input.parse()?,

			Wire:Input.parse()?,
		})
	}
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

use crate::Derive::DTO::Raw::Wire_Pair::Struct;
