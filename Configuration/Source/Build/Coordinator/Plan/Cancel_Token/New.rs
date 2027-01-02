//! # Build::Coordinator::Plan::Cancel_Token::New: a fresh uncancelled token

impl super::Struct {
	/// A fresh, uncancelled token.
	pub fn New() -> Self { Cancel_Token::default() }
}

use super::Struct as Cancel_Token;
