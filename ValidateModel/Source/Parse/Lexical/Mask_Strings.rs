//! # ValidateModel::Parse::Lexical::Mask_Strings: leaf

/// Blank the contents of string and template literals (keeping quotes and
/// newlines) so property-name scans cannot match text inside literals.
pub fn Fn(Text: &str) -> String {
	let Bytes = Text.as_bytes();

	let Length = Bytes.len();

	let mut Chars: Vec<u8> = Bytes.to_vec();

	let mut Index = 0usize;

	while Index < Length {
		let Quote = Bytes[Index];

		if Quote != b'"' && Quote != b'\'' && Quote != b'`' {
			Index += 1;

			continue;
		}

		Index += 1;

		while Index < Length {
			let Char = Bytes[Index];

			if Char == b'\\' {
				Chars[Index] = b' ';

				if Index + 1 < Length && Bytes[Index + 1] != b'\n' {
					Chars[Index + 1] = b' ';
				}

				Index += 2;

				continue;
			}

			if Char == Quote {
				Index += 1;

				break;
			}

			if Char == b'\n' && Quote != b'`' {
				break;
			}

			if Char != b'\n' && Char != b'\r' {
				Chars[Index] = b' ';
			}

			Index += 1;
		}
	}

	String::from_utf8(Chars).unwrap_or_else(|_| Text.to_string())
}
