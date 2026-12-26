//! # Boundary::Scan::Scan_Tokens: line-numbered hits of any token
//!
//! ## Contract
//!
//! - `Fn(Text, Tokens) -> Vec<(usize, &'static str)>`: line-numbered hits of
//!   any token in `Tokens` in code lines.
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
			if Code.contains(Token) {
				Out.push((Index + 1, *Token));
			}
		}
	}

	Out
}
