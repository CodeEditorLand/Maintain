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

use crate::Derive::Reverse::Sender::Patterns::Struct as Patterns;

/// Strip the leading `&` and trailing conversion method from an expression.
pub(crate) fn Fn(Expr:&str, Patterns:&Patterns) -> String {
	let Value = Expr.trim().trim_start_matches('&').trim();

	let Value = Patterns.Suffix.replace(Value, "");

	Value.trim().to_string()
}
