//! # ValidateModel::Parse::Lexical::Strip_Comments: leaf

/// Replace `//`, `/* */` and HTML comments with spaces, preserving byte
/// length and newlines so offsets still map to original line numbers.
pub fn Fn(Text: &str) -> String {
	let Bytes = Text.as_bytes();

	let Length = Bytes.len();

	let mut Chars: Vec<u8> = Bytes.to_vec();

	let mut Index = 0usize;

	// 0 = code, otherwise the active quote byte.
	let mut State: u8 = 0;

	fn Blank(Chars: &mut [u8], From: usize, To: usize) {
		let End = To.min(Chars.len());

		for At in From..End {
			if Chars[At] != b'\n' && Chars[At] != b'\r' {
				Chars[At] = b' ';
			}
		}
	}

	while Index < Length {
		let Char = Bytes[Index];

		let Next = if Index + 1 < Length { Bytes[Index + 1] } else { 0 };

		if State == 0 {
			if Char == b'/' && Next == b'/' {
				let Start = Index;

				while Index < Length && Bytes[Index] != b'\n' {
					Index += 1;
				}

				Blank(&mut Chars, Start, Index);

				continue;
			}

			if Char == b'/' && Next == b'*' {
				let Start = Index;

				Index += 2;

				while Index < Length
					&& !(Bytes[Index] == b'*'
						&& Index + 1 < Length
						&& Bytes[Index + 1] == b'/')
				{
					Index += 1;
				}

				Index = (Index + 2).min(Length);

				Blank(&mut Chars, Start, Index);

				continue;
			}

			if Char == b'<'
				&& Next == b'!'
				&& Index + 3 < Length
				&& Bytes[Index + 2] == b'-'
				&& Bytes[Index + 3] == b'-'
			{
				let Start = Index;

				Index += 4;

				while Index < Length
					&& !(Bytes[Index] == b'-'
						&& Index + 2 < Length
						&& Bytes[Index + 1] == b'-'
						&& Bytes[Index + 2] == b'>')
				{
					Index += 1;
				}

				Index = (Index + 3).min(Length);

				Blank(&mut Chars, Start, Index);

				continue;
			}

			if Char == b'"' || Char == b'\'' || Char == b'`' {
				State = Char;

				Index += 1;

				continue;
			}

			Index += 1;

			continue;
		}

		// Inside a string literal.
		if Char == b'\\' {
			Index += 2;

			continue;
		}

		if Char == State {
			State = 0;

			Index += 1;

			continue;
		}

		if Char == b'\n' && State != b'`' {
			// An unterminated single-line string: recover at end of line.
			State = 0;
		}

		Index += 1;
	}

	String::from_utf8(Chars).unwrap_or_else(|_| Text.to_string())
}
