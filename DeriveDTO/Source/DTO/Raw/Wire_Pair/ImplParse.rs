//! # DeriveDTO::DTO::Raw::Wire_Pair::ImplParse: `syn::parse::Parse for Wire_Pair` implementation
//!
//! ## Contract
//!
//! - `impl `syn::parse::Parse for Wire_Pair``: `syn::parse::Parse for
//!   Wire_Pair` implementation
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Raw::Wire_Pair`; the parent module owns the
//!   shared contract.

impl syn::parse::Parse for RawWire_Pair {
	fn parse(Input: syn::parse::ParseStream) -> syn::Result<Self> {
		Ok(Self {
			Variant: Input.parse()?,

			Arrow: Input.parse()?,

			Wire: Input.parse()?,
		})
	}
}

use syn::parse::Parser;

use crate::DTO::Raw::Wire_Pair::RawWire_Pair;
