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

impl Parse for ClosedClosedDecl {
	fn parse(Input: ParseStream) -> syn::Result<Self> {
		let mut Forms: Vec<FormClass> = Vec::new();

		while !Input.is_empty() {
			Forms.push(Input.parse()?);

			if Input.peek(Token![,]) {
				let _Comma: Token![,] = Input.parse()?;
			}
		}

		Ok(Self { Forms })
	}
}

use syn::{
	Token,
	parse::{Parse, ParseStream},
};

use crate::Closed::FormClass::ClosedFormClass as FormClass;
use super::ClosedClosedDecl;
