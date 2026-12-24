//! # Grammar::Closed::ClosedDecl::Parse: parse one `Closed_Forms!` declaration
//!
//! ## Contract
//!
//! - `Parse::parse`: parse every class of a `Closed_Forms!` declaration.
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Closed::ClosedDecl`; the parent module owns the
//!   shared contract.

use syn::Token;
use syn::parse::{Parse, ParseStream};

use crate::Closed::FormClass::Struct as FormClass;

use super::Struct;

impl Parse for Struct {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let mut Forms:Vec<FormClass> = Vec::new();

		while !Input.is_empty() {
			Forms.push(Input.parse()?);

			if Input.peek(Token![,]) {
				let _Comma:Token![,] = Input.parse()?;
			}
		}

		Ok(Self { Forms })
	}
}
