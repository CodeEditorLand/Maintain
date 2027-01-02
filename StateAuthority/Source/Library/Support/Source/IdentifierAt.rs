//! # StateAuthority::Support::Source::IdentifierAt: read one identifier starting at an offset

/// Read one identifier (`[A-Za-z0-9_]`) starting at `At`.
pub(crate) fn Fn(Text: &str, At: usize) -> String {
	let Bytes = Text.as_bytes();

	let mut End = At;

	while End < Bytes.len() {
		let Byte = Bytes[End];

		if Byte.is_ascii_alphanumeric() || Byte == b'_' {
			End += 1;
		} else {
			break;
		}
	}

	Text[At..End].to_string()
}
