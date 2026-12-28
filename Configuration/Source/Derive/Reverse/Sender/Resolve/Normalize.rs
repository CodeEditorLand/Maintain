//! # Derive::Reverse::Sender::Resolve::Normalize: Strip the leading `&` and trailing conversion method from an expression.
//!
//! ## Contract
//!
//! - `Fn`: Strip the leading `&` and trailing conversion method from an
//!   expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender::Resolve`; the parent module owns the
//!   shared contract.

/// Strip the leading `&` and trailing conversion method from an expression.
pub(crate) fn Fn(Expr:&str, Patterns:&Patterns) -> String {

	Patterns
		.Suffix
		.replace(Expr.trim().trim_start_matches('&').trim(), "")
		.trim()
		.to_string()
}

use crate::Derive::Reverse::Sender::Patterns::Struct as Patterns;
