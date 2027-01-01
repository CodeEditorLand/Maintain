//! # DeriveTrack::Track::Extract::Form::Literal: The string literal an expression is, when it is one.
//!
//! ## Contract
//!
//! - `Fn`: the string literal an expression is, when it is one.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTrack::Track::Extract::Form`; the parent module owns the
//!   shared contract.

/// The string literal an expression is, when it is one.
pub fn Fn(Expression:&Expr) -> Option<String> {

	match Expression {
		Expr::Lit(Each) => {
			match &Each.lit {
				Lit::Str(Value) => Some(Value.value()),

				_ => None,
			}
		},

		_ => None,
	}
}

use syn::{Expr, Lit};
