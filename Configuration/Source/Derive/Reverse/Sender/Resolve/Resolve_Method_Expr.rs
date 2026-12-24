//! # Derive::Reverse::Sender::Resolve::Resolve_Method_Expr: Resolves a method argument expression at a call position.
//!
//! ## Contract
//!
//! - `Fn`: Resolves a method argument expression at a call position.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender::Resolve`; the parent module owns the
//!   shared contract.

/// Resolves a method argument expression at a call position.
pub(crate) fn Fn(
	Expr:&str,

	Text:&str,

	Before:usize,

	Patterns:&Patterns,
) -> (bool, String) {
	let Value = Normalize(Expr, Patterns);

	if Value.starts_with('"')
		|| Value.starts_with("format!")
		|| Value.contains("Store::Foundation::Vocabulary")
	{
		return Resolve_Direct(&Value, Text, Before, Patterns);
	}

	if Is_Identifier(&Value) {
		if let Some((Index, RHS)) = Preceding_Assignment(Text, &Value, Before) {
			if RHS.starts_with('"')
				|| RHS.starts_with("format!")
				|| RHS.contains("Store::Foundation::Vocabulary")
			{
				return Resolve_Direct(&RHS, Text, Index, Patterns);
			}
		}

		return (false, Value);
	}

	(false, Value)
}

use crate::Derive::Reverse::Sender::Patterns::Struct as Patterns;
use crate::Derive::Reverse::Sender::Resolve::Is_Identifier::Fn as Is_Identifier;
use crate::Derive::Reverse::Sender::Resolve::Normalize::Fn as Normalize;
use crate::Derive::Reverse::Sender::Resolve::Resolve_Direct::Fn as Resolve_Direct;
use crate::Derive::Reverse::Sender::Scan::Preceding_Assignment::Fn as Preceding_Assignment;
