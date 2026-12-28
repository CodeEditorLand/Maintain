//! # Derive::DTO::Parse::Macro_Wire_Variants: Parse one `DefineTargets!` macro body into a unit enum's wire variants.
//!
//! ## Contract
//!
//! - `Fn`: Parse one `DefineTargets!` macro body into a unit enum's wire
//!   variants.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Parse`; the parent module owns the shared
//!   contract.

/// Parse one `DefineTargets!` macro body into a unit enum's wire variants.
pub(crate) fn Fn(Tokens:proc_macro2::TokenStream) -> Vec<Raw_Variant> {

	type List = syn::punctuated::Punctuated<Wire_Pair, syn::Token![,]>;

	match List::parse_terminated.parse2(Tokens) {
		Ok(Pairs) => {
			Pairs
				.into_iter()
				.map(|Each| {
					let Name = Each.Variant.to_string();

					Raw_Variant {
						Name,
						Wire_Name:Each.Wire.value(),
						Aliases:Vec::new(),
						Payload:None,
					}
				})
				.collect()
		},

		Err(_) => Vec::new(),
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

use crate::Derive::DTO::Raw::{
	Raw_Variant::Struct as Raw_Variant,
	Wire_Pair::Struct as Wire_Pair,
};
