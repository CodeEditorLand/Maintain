//! # DeriveReverse::Reverse::Sender::Resolve::Normalize: Strip the leading `&` and trailing conversion method from an expression.
//!
//! ## Contract
//!
//! - `Fn`: Strip the leading `&` and trailing conversion method from an
//!   expression.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Resolve`; the parent module
//!   owns the shared contract.

/// Strip the leading `&` and trailing conversion method from an expression.
pub fn Fn(Expr: &str, Patterns: &Patterns) -> String {
	Patterns
		.Suffix
		.replace(Expr.trim().trim_start_matches('&').trim(), "")
		.trim()
		.to_string()
}

use crate::Reverse::Sender::Patterns::SenderPatterns as Patterns;
