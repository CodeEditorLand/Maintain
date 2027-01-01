//! # DeriveTrack::Track::Extract::Form::IsMethod: Whether an expression is the named binding.
//!
//! ## Contract
//!
//! - `Fn`: whether an expression is the named binding.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTrack::Track::Extract::Form`; the parent module owns
//!   the shared contract.

/// Whether an expression is the named binding.
pub fn Fn(Expression: &Expr, Name: &str) -> bool {
	match Expression {
		Expr::Path(Each) => {
			match Each.path.segments.last() {
				Some(Value) => Value.ident.to_string() == Name,

				None => false,
			}
		},

		_ => false,
	}
}

use syn::Expr;
