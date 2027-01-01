//! # DeriveChannel::Channel::Extract::Table::ImplParse: `Parse for Table` implementation
//!
//! ## Contract
//!
//! - `impl `Parse for Table``: parses the `Variant => "wire",` pairs in source
//!   order.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::Table`; the parent module
//!   owns the shared contract.

impl Parse for ExtractTable {
	fn parse(Input: ParseStream<'_>) -> syn::Result<Self> {
		let mut Pair: Vec<(String, String)> = Vec::new();

		while !Input.is_empty() {
			let Variant: syn::Ident = Input.parse()?;

			Input.parse::<syn::Token![=>]>()?;

			Pair.push((
				Variant.to_string(),
				{
					let Eliminated: syn::LitStr = Input.parse()?;

					Eliminated
				}
				.value(),
			));

			match Input.peek(syn::Token![,]) {
				true => {
					Input.parse::<syn::Token![,]>()?;
				},

				false => {},
			}
		}

		Ok(ExtractTable { Pair })
	}
}

use syn::parse::{Parse, ParseStream};

use crate::Channel::Extract::Table::ExtractTable;
