//! # Derive::SkyChannel::Extract::Emit::Suffix::Kebab: The kebab-case spelling of a camelCase suffix.
//!
//! ## Contract
//!
//! - `Fn`: the kebab-case spelling of a camelCase suffix (`setHtml` ->
//!   `set-html`).
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Suffix`; the parent
//!   module owns the shared contract.

/// The kebab-case spelling of a camelCase suffix (`setHtml` -> `set-html`).
pub(crate) fn Fn(Text:&str) -> String {
	let Chars:Vec<char> = Text.chars().collect();

	let mut Out = String::new();

	for (Index, Char) in Chars.iter().enumerate() {
		if Char.is_ascii_uppercase() {
			let Previous_Upper =
				Index > 0 && Chars[Index - 1].is_ascii_uppercase();

			let Next_Lower = Chars
				.get(Index + 1)
				.is_some_and(|Next| Next.is_ascii_lowercase());

			if Index > 0
				&& (!Previous_Upper || Next_Lower)
				&& !Out.ends_with('-')
			{
				Out.push('-');
			}

			Out.push(Char.to_ascii_lowercase());
		} else {
			Out.push(*Char);
		}
	}

	Out
}
