//! # Test::DispatchRoutes::Support::LiteralTokens: Collect string literal tokens anywhere inside a pattern token stream.

/// Collect string literal tokens anywhere inside a pattern token stream.
pub(crate) fn Fn(Tokens: &proc_macro2::TokenStream, Found: &mut Vec<String>) {
	for Tree in Tokens.clone() {
		match Tree {
			proc_macro2::TokenTree::Literal(Value) => {
				if let Ok(Lit::Str(Text)) =
					syn::parse2::<Lit>(proc_macro2::TokenStream::from(
						proc_macro2::TokenTree::Literal(Value),
					)) {
					Found.push(Text.value());
				}
			},

			proc_macro2::TokenTree::Group(Value) => {
				Fn(&Value.stream(), Found);
			},

			_ => {},
		}
	}
}

use syn::Lit;
