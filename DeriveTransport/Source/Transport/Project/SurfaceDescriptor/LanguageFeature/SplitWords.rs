//! # DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature::SplitWords: split a CamelCase identifier into lowercase words
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<String>`: splits on `$`, `_`, `-` and lower-to-upper
//!   CamelCase boundaries and lowercases each word.
//! - Splits identifiers only; it does not match or classify them.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature`;
//!   the parent module owns the shared contract.

/// Split a CamelCase identifier into lowercase words.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Text: &str,
) -> Vec<String> {
	let mut Words: Vec<String> = Vec::new();

	let mut Current = String::new();

	let mut Previous_Lower = false;

	for Character in Text.chars() {
		if Character == '$' || Character == '_' || Character == '-' {
			if !Current.is_empty() {
				Words.push(Current.to_ascii_lowercase());

				Current.clear();
			}

			Previous_Lower = false;

			continue;
		}

		if Character.is_ascii_uppercase()
			&& Previous_Lower
			&& !Current.is_empty()
		{
			Words.push(Current.to_ascii_lowercase());

			Current.clear();
		}

		Previous_Lower =
			Character.is_ascii_lowercase() || Character.is_ascii_digit();

		Current.push(Character);
	}

	if !Current.is_empty() {
		Words.push(Current.to_ascii_lowercase());
	}

	Words
}
