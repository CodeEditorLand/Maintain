//! # Code::Form::Identifiers: identifier tokens of a signature or heritage text
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> Vec<String>`: identifier tokens of a signature or
//!   heritage text.
//!
//! ## Limits
//!
//! - One leaf of `Code::Form`; the parent module owns the shared contract.

/// Identifier tokens of a signature or heritage text.
pub(crate) fn Fn(Text: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Current = String::new();

	for Ch in Text.chars() {
		if Ch.is_alphanumeric() || Ch == '_' || Ch == '$' {
			Current.push(Ch);
		} else if !Current.is_empty() {
			Out.push(std::mem::take(&mut Current));
		}
	}

	if !Current.is_empty() {
		Out.push(Current);
	}

	Out
}
