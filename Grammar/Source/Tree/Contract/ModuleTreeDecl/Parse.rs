//! # Grammar::Tree::Contract::ModuleTreeDecl::Parse: parse one `ModuleTree!` declaration
//!
//! ## Contract
//!
//! - `Parse::parse`: parse `Module`, `Directory`, `Family` and `Surfaces`.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Tree::Contract::ModuleTreeDecl`; the parent module
//!   owns the shared contract.

impl Parse for ContractModuleTreeDecl {
	fn parse(Input: ParseStream) -> syn::Result<Self> {
		let mut Module: Option<Ident> = None;

		let mut Directory: Option<LitStr> = None;

		let mut Family: Option<LitStr> = None;

		let mut Surfaces: Option<LitStr> = None;

		while !Input.is_empty() {
			let Key: Ident = Input.parse()?;

			Input.parse::<Token![:]>()?;

			match Key.to_string().as_str() {
				"Module" => Module = Some(Input.parse()?),

				"Directory" => Directory = Some(Input.parse()?),

				"Family" => Family = Some(Input.parse()?),

				"Surfaces" => Surfaces = Some(Input.parse()?),

				Other => {
					return Err(syn::Error::new(
						Key.span(),
						format!("unknown ModuleTree key `{Other}`"),
					));
				},
			}

			if Input.peek(Token![,]) {
				let _Comma: Token![,] = Input.parse()?;
			}
		}

		let Directory = match Directory {
			Some(Each) => Each,

			None => {
				return Err(syn::Error::new(
					proc_macro2::Span::call_site(),
					"ModuleTree requires a `Directory`",
				));
			},
		};

		Ok(Self { Module, Directory, Family, Surfaces })
	}
}

use syn::{
	Ident,
	LitStr,
	Token,
	parse::{Parse, ParseStream},
};

use super::ContractModuleTreeDecl;
