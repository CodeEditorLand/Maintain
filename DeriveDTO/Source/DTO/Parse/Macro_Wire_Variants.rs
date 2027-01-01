//! # DeriveDTO::DTO::Parse::Macro_Wire_Variants: Parse one `DefineTargets!` macro body into a unit enum's wire variants.
//!
//! ## Contract
//!
//! - `Fn`: Parse one `DefineTargets!` macro body into a unit enum's wire
//!   variants.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Parse`; the parent module owns the shared
//!   contract.

/// Parse one `DefineTargets!` macro body into a unit enum's wire variants.
pub fn Fn(Tokens: TokenStream) -> Vec<Raw_Variant> {
	type List = syn::punctuated::Punctuated<Wire_Pair, syn::Token![,]>;

	match List::parse_terminated.parse2(Tokens) {
		Ok(Pairs) => {
			Pairs
				.into_iter()
				.map(|Each| {
					let Name = Each.Variant.to_string();

					Raw_Variant {
						Name,
						Wire_Name: Each.Wire.value(),
						Aliases: Vec::new(),
						Payload: None,
					}
				})
				.collect()
		},

		Err(_) => Vec::new(),
	}
}

use syn::parse::Parser;
use proc_macro2::TokenStream;

use crate::DTO::Raw::{
	Raw_Variant::RawRaw_Variant as Raw_Variant,
	Wire_Pair::RawWire_Pair as Wire_Pair,
};
