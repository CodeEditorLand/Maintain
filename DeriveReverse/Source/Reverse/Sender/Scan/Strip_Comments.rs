//! # DeriveReverse::Reverse::Sender::Scan::Strip_Comments: Remove Rust line and block comments without touching string literals.
//!
//! ## Contract
//!
//! - `Fn`: Remove Rust line and block comments without touching string
//!   literals.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Scan`; the parent module owns the
//!   shared contract.

/// Remove Rust line and block comments without touching string literals.
pub fn Fn(Text:&str) -> String {

	let mut Out = String::new();

	let mut Cursor = 0;

	let mut In_String = false;

	let mut In_Block = false;

	let mut In_Line = false;

	while Cursor < Text.len() {
		let Some((Char, Length)) = Hosted::Text::Next_Char::Fn(Text, Cursor)

		else {
			break;
		};

		let Next = Hosted::Text::Next_Char::Fn(Text, Cursor + Length)
			.map_or('\0', |(Next, _)| Next);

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
				if let Some((Escaped, Width)) =
					Hosted::Text::Next_Char::Fn(Text, Cursor + Length)

				{
					Out.push(Escaped);

					Cursor += Length + Width;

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
