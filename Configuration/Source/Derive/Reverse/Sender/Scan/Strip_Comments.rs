//! # Derive::Reverse::Sender::Scan::Strip_Comments: Remove Rust line and block comments without touching string literals.
//!
//! ## Contract
//!
//! - `Fn`: Remove Rust line and block comments without touching string
//!   literals.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender::Scan`; the parent module owns the
//!   shared contract.

/// Remove Rust line and block comments without touching string literals.
pub(crate) fn Fn(Text:&str) -> String {

	let mut Out = String::new();

	let mut Cursor = 0;

	let mut In_String = false;

	let mut In_Block = false;

	let mut In_Line = false;

	while Cursor < Text.len() {
		let Char = Text[Cursor..].chars().next().unwrap();

		let Length = Char.len_utf8();

		let Next = Text[Cursor + Length..].chars().next().unwrap_or('\0');

		if In_Line {
			if Char == '\n' {
				In_Line = false;

				Out.push(Char);
			}

			Cursor += Length;

			continue;
		}

		if In_Block {
			if Char == '*' && Next == '/' {
				In_Block = false;

				Cursor += Length + Next.len_utf8();

				continue;
			}

			Cursor += Length;

			continue;
		}

		if In_String {
			Out.push(Char);

			if Char == '\\' {
				if Cursor + Length < Text.len() {
					let Escaped =
						Text[Cursor + Length..].chars().next().unwrap();

					Out.push(Escaped);

					Cursor += Length + Escaped.len_utf8();

					continue;
				}
			} else if Char == '"' {
				In_String = false;
			}

			Cursor += Length;

			continue;
		}

		if Char == '/' && Next == '/' {
			In_Line = true;

			Cursor += Length + Next.len_utf8();

			continue;
		}

		if Char == '/' && Next == '*' {
			In_Block = true;

			Cursor += Length + Next.len_utf8();

			continue;
		}

		if Char == '"' {
			In_String = true;

			Out.push(Char);

			Cursor += Length;

			continue;
		}

		Out.push(Char);

		Cursor += Length;
	}

	Out
}
