//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer::MatchBrace: match a balanced TypeScript brace
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Start:usize) -> Option<usize>`: return the byte index of
//!   the brace closing the block opened at `Start`, or `None` when the text is
//!   unbalanced.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer`; the parent
//!   module owns the shared contract.

/// Match the brace closing the block opened at `Start`.
pub fn Fn(Text: &str, Start: usize) -> Option<usize> {
	let mut Depth = 0usize;

	for (Offset, Character) in Text[Start..].char_indices() {
		if Character == '{' {
			Depth += 1;
		} else if Character == '}' {
			Depth -= 1;

			if Depth == 0 {
				return Some(Start + Offset);
			}
		}
	}

	None
}
