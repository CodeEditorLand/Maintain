//! # Derive::Reverse::Sender::Resolve::Resolve_Format: Resolves one `format!("...", ...)` method expression.
//!
//! ## Contract
//!
//! - `Fn`: Resolves one `format!("...", ...)` method expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender::Resolve`; the parent module owns the
//!   shared contract.

/// Resolves one `format!("...", ...)` method expression.
pub(crate) fn Fn(
	Expr:&str,

	Text:&str,

	Before:usize,

	Patterns:&Patterns,
) -> Option<String> {
	let Calls = Find_Calls(Expr, &Patterns.Format);

	let Call = Calls.first()?;

	if Call.Args.is_empty() {
		return None;
	}

	let Template = Call.Args[0].trim();

	let Literal = Patterns.Literal.captures(Template)?;

	let mut Out = Literal.get(1)?.as_str().to_string();

	for Arg in Call.Args.iter().skip(1) {
		if !Out.contains("{}") {
			break;
		}

		let Prefix = Resolve_Prefix(Arg, Text, Before, Patterns)?;

		Out = Out.replacen("{}", &Prefix, 1);
	}

	if Out.contains("{}") {
		return None;
	}

	Some(Out)
}

use crate::Derive::Reverse::Sender::Patterns::Struct as Patterns;
use crate::Derive::Reverse::Sender::Resolve::Resolve_Prefix::Fn as Resolve_Prefix;
use crate::Derive::Reverse::Sender::Scan::Find_Calls::Fn as Find_Calls;
