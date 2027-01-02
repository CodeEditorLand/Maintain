//! # Scenario::Assertion::Unquote: one helper leaf of the assertion evaluator
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Unquote` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Strips matching quotes from a filter literal.
pub(super) fn Fn(Text: &str) -> String {
	let Bytes = Text.as_bytes();

	if Bytes.len() >= 2
		&& ((Bytes[0] == b'"' && Bytes[Bytes.len() - 1] == b'"')
			|| (Bytes[0] == b'\'' && Bytes[Bytes.len() - 1] == b'\''))
	{
		return Text[1..Text.len() - 1].to_string();
	}

	Text.to_string()
}

