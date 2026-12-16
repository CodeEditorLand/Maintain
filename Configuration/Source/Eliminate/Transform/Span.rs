//! # Eliminate::Transform::Span: a span or token list as byte offsets
//!
//! ## What this is
//!
//! Convert `proc_macro2` spans into byte ranges in the source text: one span
//! by its line/column endpoints, a tokenised node by joining its first and
//! last token spans, and a statement's range by widening to its whole line
//! when nothing else sits on that line.
//!
//! ## Why it exists
//!
//! The byte-preserving path edits the original text by range. `proc_macro2`
//! reports one-based lines and character columns while a splice needs byte
//! offsets, and a multi-line statement owns the line break that follows it.
//! One place performs the conversion so no caller re-derives it.
//!
//! ## What it refuses
//!
//! - A call-site span: `0..0` is treated as "no location data".
//! - A guessed column: an unrepresentable column returns `None`.
//! - A byte slice: offsets are characters, converted one at a time.

use proc_macro2::Span as Macro_Span;
use quote::ToTokens;

/// The byte range a span covers in the source, when it carries one.
pub fn Fn(Each:Macro_Span, Source:&str) -> Option<(usize, usize)> {
	let Start = Each.start();

	let End = Each.end();

	let StartByte = LineColToByte(Source, Start.line, Start.column)?;

	let EndByte = LineColToByte(Source, End.line, End.column)?;

	match StartByte == 0 && EndByte == 0 {
		true => None,

		false => Some((StartByte, EndByte)),
	}
}

/// The byte range covering a node's first through last token.
pub fn Tokens<T: ToTokens>(Node:&T, Source:&str) -> Option<(usize, usize)> {
	let mut Stream = proc_macro2::TokenStream::new();

	Node.to_tokens(&mut Stream);

	let Trees:Vec<_> = Stream.into_iter().collect();

	let First = Trees.first()?.span();

	let Last = Trees.last()?.span();

	let Joined = First.join(Last)?;

	Fn(Joined, Source)
}

/// The byte range to delete for a statement spanning `Start..End`: the whole
/// line when only whitespace surrounds it, otherwise the statement and any
/// spaces that follow it.
pub fn Delete(Start:usize, End:usize, Source:&str) -> (usize, usize) {
	let Bytes = Source.as_bytes();

	let mut LineStart = Start;

	while LineStart > 0 && Bytes[LineStart - 1] != b'\n' {
		LineStart -= 1;
	}

	let Prefix = Source.get(LineStart..Start).unwrap_or("");

	let mut LineEnd = End;

	while LineEnd < Bytes.len() && Bytes[LineEnd] != b'\n' {
		LineEnd += 1;
	}

	let Suffix = Source.get(End..LineEnd).unwrap_or("");

	let Alone = Prefix.trim().is_empty() && Suffix.trim().is_empty();

	match Alone {
		true => {
			let After = match LineEnd < Bytes.len() && Bytes[LineEnd] == b'\n'
			{
				true => LineEnd + 1,

				false => LineEnd,
			};

			(LineStart, After)
		},

		false => {
			let mut Trimmed = End;

			while Trimmed < Bytes.len() {
				match Bytes[Trimmed] {
					b' ' | b'\t' => Trimmed += 1,

					_ => break,
				}
			}

			(Start, Trimmed)
		},
	}
}

/// Convert a one-based line and a zero-based character column to a byte
/// offset.
fn LineColToByte(Source:&str, Line:usize, Col:usize) -> Option<usize> {
	match Line {
		0 => return None,

		_ => {},
	}

	let mut CurrentLine = 1usize;

	let mut LineStart = 0usize;

	for (ByteIdx, Character) in Source.char_indices() {
		match CurrentLine == Line {
			true => {
				LineStart = ByteIdx;

				break;
			},

			false => {},
		}

		match Character == '\n' {
			true => CurrentLine += 1,

			false => {},
		}
	}

	match CurrentLine == Line {
		true => {},

		false => return None,
	}

	// Walk Col characters forward from the start of the line.
	let mut ByteOffset = LineStart;

	for _ in 0..Col {
		match ByteOffset >= Source.len() {
			true => return None,

			false => {},
		}

		let Character = Source[ByteOffset..].chars().next()?;

		ByteOffset += Character.len_utf8();
	}

	Some(ByteOffset)
}
