//! # CodegenDTO::Generator::DTO::Alias::Tokens: render one alias node and its children
//!
//! ## Contract
//!
//! - `Fn(Node:&Struct) -> TokenStream`: render one alias node and its children
//!   as Rust tokens.

/// Render one alias node and its children as Rust tokens.
pub fn Fn(Node: &AliasNode) -> TokenStream {
	let mut Out = TokenStream::new();

	for (Name, Target) in &Node.Aliases {
		let Ident = Ident::new(Name, Span::call_site());

		let Target_Path: syn::Path =
			syn::parse_str(Target).unwrap_or_else(|_| {
				syn::parse_str::<syn::Path>("Common::Unknown")
					.expect("static path")
			});

		Out.extend(quote! { pub type #Ident = #Target_Path; });
	}

	for (Name, Child) in &Node.Children {
		let Ident = Ident::new(Name, Span::call_site());

		let Body = Fn(Child);

		Out.extend(quote! { pub mod #Ident { #Body } });
	}

	Out
}

use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;

use super::Node::AliasNode;
