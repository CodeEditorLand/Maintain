//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Suffix::Suffix_Candidates: The suffix candidates one string literal can name.
//!
//! ## Contract
//!
//! - `Fn`: the suffix candidates one string literal can name: every word-like
//!   token (prose and doc comments included) after a `sky://<group>/` prefix or
//!   after its last `.`, `:` or `/` separator, plus its kebab-case spelling.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit::Suffix`; the parent module
//!   owns the shared contract.

/// The suffix candidates one string literal can name: every word-like token
/// (prose and doc comments included) after a `sky://<group>/` prefix or after
/// its last `.`, `:` or `/` separator, plus its kebab-case spelling.
pub fn Fn(Text:&str) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	let mut Token = String::new();

	for Char in Text.chars() {
		if Char.is_ascii_alphanumeric()

			|| matches!(Char, '_' | '-' | '.' | '/' | ':')

		{
			Token.push(Char);
		} else if !Token.is_empty() {
			Add_Suffix_Token(&Token, &mut Out);

			Token.clear();
		}
	}

	if !Token.is_empty() {
		Add_Suffix_Token(&Token, &mut Out);
	}

	Out
}

use crate::SkyChannel::Extract::Emit::Suffix::Add_Suffix_Token::Fn as Add_Suffix_Token;
