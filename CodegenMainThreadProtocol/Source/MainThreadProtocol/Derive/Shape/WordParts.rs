//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape::WordParts: split a PascalCase word into lowercase parts
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> Vec<String>`: split on uppercase boundaries after
//!   lowercase letters or digits and return the lowercase alphanumeric parts.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Shape`; the parent
//!   module owns the shared contract.

/// Split a PascalCase word into lowercase parts.
pub fn Fn(Text: &str) -> Vec<String> {
	let mut Parts: Vec<String> = Vec::new();

	let mut Current = String::new();

	let Characters: Vec<char> = Text.chars().collect();

	for (Position, Character) in Characters.iter().enumerate() {
		if Character.is_ascii_uppercase()
			&& Position > 0
			&& (Characters[Position - 1].is_ascii_lowercase()
				|| Characters[Position - 1].is_ascii_digit())
		{
			if !Current.is_empty() {
				Parts.push(Current.clone());

				Current.clear();
			}
		}

		if Character.is_ascii_alphanumeric() {
			Current.push(Character.to_ascii_lowercase());
		}
	}

	if !Current.is_empty() {
		Parts.push(Current);
	}

	Parts
}
