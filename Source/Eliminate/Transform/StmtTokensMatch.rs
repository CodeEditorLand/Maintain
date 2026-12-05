
//! # Eliminate::Transform::StmtTokensMatch: two statements, same tokens
//!
//! ## What this is
//!
//! Compare two statements by the text of their token streams.
//!
//! ## Why it exists
//!
//! The mutated AST is matched against a second parse of the original source,
//! and the two trees carry no shared identity. Comparing tokens is what
//! recognises a surviving statement without depending on positions.
//!
//! ## What it refuses
//!
//! - A span comparison: positions are unavailable on the fallback path.
//! - A source-text comparison: whitespace is not part of a token stream.
//! - A structural equality: two spellings of one token stream match.

/// Whether two statements carry the same tokens.
pub fn Fn(A:&syn::Stmt, B:&syn::Stmt) -> bool {
	use quote::ToTokens;

	let mut Left = proc_macro2::TokenStream::new();

	let mut Right = proc_macro2::TokenStream::new();

	A.to_tokens(&mut Left);

	B.to_tokens(&mut Right);

	Left.to_string() == Right.to_string()
}
