//! # DeriveDiscard::Discard::Extract::First_Literal: The first string literal in one token stream.
//!
//! ## Contract
//!
//! - `Fn`: The first string literal in one token stream.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDiscard::Discard::Extract`; the parent module owns the shared
//!   contract.

/// The first string literal in one token stream.
pub fn Fn(Tokens:proc_macro2::TokenStream) -> Option<String> {

	for Tree in Tokens {
		if let proc_macro2::TokenTree::Literal(Value) = Tree {
			if let Ok(Text) =
				syn::parse2::<syn::LitStr>(proc_macro2::TokenStream::from(
					proc_macro2::TokenTree::Literal(Value),
				)) {
				return Some(Text.value());
			}
		}
	}

	None
}
