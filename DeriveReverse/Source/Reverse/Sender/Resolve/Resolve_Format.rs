//! # DeriveReverse::Reverse::Sender::Resolve::Resolve_Format: Resolves one `format!("...", ...)` method expression.
//!
//! ## Contract
//!
//! - `Fn`: Resolves one `format!("...", ...)` method expression.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Resolve`; the parent module
//!   owns the shared contract.

/// Resolves one `format!("...", ...)` method expression.
pub fn Fn(
	Expr: &str,

	Text: &str,

	Before: usize,

	Patterns: &Patterns,
) -> Option<String> {
	let Calls = Find_Calls(Expr, &Patterns.Format);

	let Call = Calls.first()?;

	if Call.Args.is_empty() {
		return None;
	}

	let Literal = Patterns.Literal.captures(Call.Args[0].trim())?;

	let mut Out = Literal.get(1)?.as_str().to_string();

	for Arg in Call.Args.iter().skip(1) {
		if !Out.contains("{}") {
			break;
		}

		Out = Out.replacen(
			"{}",
			&Resolve_Prefix(Arg, Text, Before, Patterns)?,
			1,
		);
	}

	if Out.contains("{}") {
		return None;
	}

	Some(Out)
}

use crate::Reverse::Sender::{
	Patterns::SenderPatterns as Patterns,
	Resolve::Resolve_Prefix::Fn as Resolve_Prefix,
	Scan::Find_Calls::Fn as Find_Calls,
};
