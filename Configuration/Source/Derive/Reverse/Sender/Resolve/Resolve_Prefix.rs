//! # Derive::Reverse::Sender::Resolve::Resolve_Prefix: Resolves a `Target::Enum::<Variant>` prefix expression.
//!
//! ## Contract
//!
//! - `Fn`: Resolves a `Target::Enum::<Variant>` prefix expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender::Resolve`; the parent module owns the
//!   shared contract.

/// Resolves a `Target::Enum::<Variant>` prefix expression.
pub(crate) fn Fn(
	Expr:&str,

	Text:&str,

	Before:usize,

	Patterns:&Patterns,
) -> Option<String> {
	if let Some(Each) = Patterns.Prefix.captures(Expr) {
		return Each.get(1).map(|Match| Match.as_str().to_string());
	}

	let Identifier = Expr.trim();

	if !Is_Identifier(Identifier) {
		return None;
	}

	let Assignment = Preceding_Assignment(Text, Identifier, Before)?;

	let Each = Patterns.Prefix.captures(&Assignment.1)?;

	Each.get(1).map(|Match| Match.as_str().to_string())
}

use crate::Derive::Reverse::Sender::Patterns::Struct as Patterns;
use crate::Derive::Reverse::Sender::Resolve::Is_Identifier::Fn as Is_Identifier;
use crate::Derive::Reverse::Sender::Scan::Preceding_Assignment::Fn as Preceding_Assignment;
