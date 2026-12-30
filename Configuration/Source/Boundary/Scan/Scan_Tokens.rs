//! # Boundary::Scan::Scan_Tokens: line-numbered hits of any token
//!
//! ## Contract
//!
//! - `Fn(Text, Tokens) -> Vec<(usize, &'static str)>`: line-numbered hits of
//!   any token in `Tokens` in code lines; a token matches only as a whole
//!   file-name token, so `EnvKeys.rs` is not `Keys.rs` and
//!   `SkyBridgeAdaptersPolicy.json` is not `Policy.json`.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.

/// Line-numbered hits of any token in `Tokens` in code lines.
pub(in crate::Boundary) fn Fn(
	Text:&str,

	Tokens:&[&'static str],
) -> Vec<(usize, &'static str)> {
	let mut Out = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim_start();

		if Trimmed.starts_with("//")
			|| Trimmed.starts_with('*')
			|| Trimmed.starts_with("/*")
		{
			continue;
		}

		let Code = match Line.find("//") {
			Some(At) => &Line[..At],

			None => Line,
		};

		for Token in Tokens {
			if Contains_Token(Code, Token) {
				Out.push((Index + 1, *Token));
			}
		}
	}

	Out
}

/// Whether `Token` occurs in `Code` as a whole file-name token.
fn Contains_Token(Code:&str, Token:&str) -> bool {
	let Bytes = Code.as_bytes();

	let Token_Bytes = Token.as_bytes();

	if Token_Bytes.is_empty() || Token_Bytes.len() > Bytes.len() {
		return false;
	}

	let Word = |Byte:u8| Byte.is_ascii_alphanumeric() || Byte == b'_';

	let mut Index = 0usize;

	while Index + Token_Bytes.len() <= Bytes.len() {
		if &Bytes[Index..Index + Token_Bytes.len()] == Token_Bytes {
			let Before = Index == 0 || !Word(Bytes[Index - 1]);

			let After = Token.ends_with('/')
				|| Index + Token_Bytes.len() == Bytes.len()
				|| !Word(Bytes[Index + Token_Bytes.len()]);

			if Before && After {
				return true;
			}
		}

		Index += 1;
	}

	false
}
