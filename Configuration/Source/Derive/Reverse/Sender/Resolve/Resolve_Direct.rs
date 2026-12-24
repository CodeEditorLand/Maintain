//! # Derive::Reverse::Sender::Resolve::Resolve_Direct: Resolves a direct string literal, `format!` or vocabulary constant.
//!
//! ## Contract
//!
//! - `Fn`: Resolves a direct string literal, `format!` or vocabulary constant.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender::Resolve`; the parent module owns the
//!   shared contract.

use crate::Derive::Reverse::Sender::Patterns::Struct as Patterns;
use crate::Derive::Reverse::Sender::Resolve::Normalize::Fn as Normalize;
use crate::Derive::Reverse::Sender::Resolve::Resolve_Format::Fn as Resolve_Format;

/// Resolves a direct string literal, `format!` or vocabulary constant.
pub(crate) fn Fn(
	Expr:&str,

	Text:&str,

	Before:usize,

	Patterns:&Patterns,
) -> (bool, String) {
	let Value = Normalize(Expr, Patterns);

	if let Some(Each) = Patterns.Literal.captures(&Value) {
		return (
			true,
			Each.get(1)
				.map(|Match| Match.as_str().to_string())
				.unwrap_or_default(),
		);
	}

	if Value.starts_with("format!") {
		return match Resolve_Format(&Value, Text, Before, Patterns) {
			Some(Formatted) => (true, Formatted),

			None => (false, Value),
		};
	}

	if Value.contains("Store::Foundation::Vocabulary::IPC::Url_Open_External") {
		return (true, String::from("url:openExternal"));
	}

	(false, Value)
}
