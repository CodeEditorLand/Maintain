//! # Grammar::Closed::FormClass::Parse: parse one class of closed forms
//!
//! ## Contract
//!
//! - `Parse::parse`: parse `Class("name" => "help", ...)`.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Closed::FormClass`; the parent module owns the
//!   shared contract.

impl Parse for ClosedFormClass {
	fn parse(Input: ParseStream) -> syn::Result<Self> {
		let Class: Ident = Input.parse()?;

		let Content;

		syn::parenthesized!(Content in Input);

		let mut Rows: Vec<(String, String)> = Vec::new();

		while !Content.is_empty() {
			let Name: LitStr = Content.parse()?;

			let _Arrow: Token![=>] = Content.parse()?;

			let Help: LitStr = Content.parse()?;

			Rows.push((Name.value(), Help.value()));

			if Content.peek(Token![,]) {
				let _Comma: Token![,] = Content.parse()?;
			}
		}

		Ok(Self { Class, Rows })
	}
}

use syn::{
	Ident,
	LitStr,
	Token,
	parse::{Parse, ParseStream},
};

use super::ClosedFormClass;
