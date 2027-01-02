//! # ValidateModel::Parse::Lexical::Astro_Masked: leaf

/// Keep only Astro frontmatter and `<script>` bodies in a same-length buffer
/// (everything else becomes spaces; newlines are kept).
pub fn Fn(Text: &str) -> String {
	let Bytes = Text.as_bytes();

	let Length = Bytes.len();

	let mut Out: Vec<u8> = Bytes
		.iter()
		.map(|Byte| {
			match *Byte {
				b'\n' | b'\r' => *Byte,

				_ => b' ',
			}
		})
		.collect();

	// `<script>` bodies are searched only after the frontmatter: a frontmatter
	// comment or string may mention `<script>` without being a tag.
	let mut Search = 0usize;

	// Frontmatter: the first line is exactly `---` (optionally trailing
	// spaces), ending at the next such line.
	if Bytes.starts_with(b"---") {
		let mut Line_End = 3usize;

		while Line_End < Length && Bytes[Line_End] != b'\n' {
			Line_End += 1;
		}

		let Header_Ok = Bytes[3..Line_End]
			.iter()
			.all(|Byte| *Byte == b' ' || *Byte == b'\r' || *Byte == b'\t');

		if Header_Ok {
			let Body_Start =
				if Line_End < Length { Line_End + 1 } else { Line_End };

			let mut At = Body_Start;

			let mut Body_End = Length;

			while At < Length {
				let mut Eol = At;

				while Eol < Length && Bytes[Eol] != b'\n' {
					Eol += 1;
				}

				let Trimmed: Vec<u8> = Bytes[At..Eol]
					.iter()
					.cloned()
					.filter(|Byte| {
						*Byte != b' ' && *Byte != b'\r' && *Byte != b'\t'
					})
					.collect();

				if Trimmed.as_slice() == b"---" {
					Body_End = At;

					break;
				}

				At = if Eol < Length { Eol + 1 } else { Eol };
			}

			for Index in Body_Start..Body_End {
				Out[Index] = Bytes[Index];
			}

			Search = Body_End;
		}
	}

	// `<script ...> ... </script>` bodies.
	while Search < Length {
		let mut Found: Option<usize> = None;

		let mut Index = Search;

		while Index + 7 <= Length {
			if &Bytes[Index..Index + 7] == b"<script".as_slice() {
				Found = Some(Index);

				break;
			}

			Index += 1;
		}

		let Some(Start) = Found else {
			break;
		};

		let mut Open_End = Start + 7;

		while Open_End < Length && Bytes[Open_End] != b'>' {
			Open_End += 1;
		}

		if Open_End >= Length {
			break;
		}

		// A self-closing `<script ... />` tag has no body: skip it instead of
		// copying the surrounding markup as if it were script source.
		let mut Before_Close = Open_End;

		while Before_Close > Start
			&& matches!(Bytes[Before_Close - 1], b' ' | b'\t' | b'\r' | b'\n')
		{
			Before_Close -= 1;
		}

		if Before_Close > Start && Bytes[Before_Close - 1] == b'/' {
			Search = Open_End + 1;

			continue;
		}

		let Body_Start = Open_End + 1;

		let mut End = Body_Start;

		let mut Body_End = Length;

		while End + 9 <= Length {
			if &Bytes[End..End + 9] == b"</script>".as_slice() {
				Body_End = End;

				break;
			}

			End += 1;
		}

		for Index in Body_Start..Body_End {
			Out[Index] = Bytes[Index];
		}

		Search = if Body_End < Length { Body_End + 9 } else { Length };
	}

	String::from_utf8_lossy(&Out).into_owned()
}
