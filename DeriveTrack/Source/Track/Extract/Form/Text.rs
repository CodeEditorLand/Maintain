//! # DeriveTrack::Track::Extract::Form::Text: The source text of one expression, for an unclassified form.
//!
//! ## Contract
//!
//! - `Fn`: the source text of one expression, for an unclassified form.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTrack::Track::Extract::Form`; the parent module owns the
//!   shared contract.

/// The source text of one expression, for an unclassified form.
pub fn Fn(Expression:&Expr) -> String {

	use quote::ToTokens;

	Expression.to_token_stream().to_string()
}

use syn::Expr;
