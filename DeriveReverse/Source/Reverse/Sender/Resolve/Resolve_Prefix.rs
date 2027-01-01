//! # DeriveReverse::Reverse::Sender::Resolve::Resolve_Prefix: Resolves a `Target::Enum::<Variant>` prefix expression.
//!
//! ## Contract
//!
//! - `Fn`: Resolves a `Target::Enum::<Variant>` prefix expression.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Resolve`; the parent module
//!   owns the shared contract.

/// Resolves a `Target::Enum::<Variant>` prefix expression.
pub fn Fn(
	Expr: &str,

	Text: &str,

	Before: usize,

	Patterns: &Patterns,
) -> Option<String> {
	if let Some(Each) = Patterns.Prefix.captures(Expr) {
		return Each.get(1).map(|Match| Match.as_str().to_string());
	}

	let Identifier = Expr.trim();

	if !Is_Identifier(Identifier) {
		return None;
	}

	Patterns
		.Prefix
		.captures(&Preceding_Assignment(Text, Identifier, Before)?.1)?
		.get(1)
		.map(|Match| Match.as_str().to_string())
}

use crate::Reverse::Sender::{
	Patterns::SenderPatterns as Patterns,
	Resolve::Is_Identifier::Fn as Is_Identifier,
	Scan::Preceding_Assignment::Fn as Preceding_Assignment,
};
