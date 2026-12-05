//! # Eliminate::Transform::Patch::Span: a span's byte range
//!
//! ## What this is
//!
//! Turn a `proc_macro2` span into a pair of byte offsets in the source, by
//! converting both of its line/column endpoints.
//!
//! ## Why it exists
//!
//! `proc_macro2` reports one-based lines and character columns; a splice
//! needs byte offsets. Both endpoints must convert, and a span that reports
//! `0..0` is the signal that the compiler carries no location data at all.
//!
//! ## What it refuses
//!
//! - A call-site span: `0..0` is treated as "no location data".
//! - A guessed column: an unrepresentable column returns `None`.
//! - A byte slice: offsets are characters, converted one at a time.
//!
//! Implementation detail: `LineColToByte` is the conversion this file alone
//! calls.

use proc_macro2::Span;

/// The byte range a span covers in the source, when it carries one.
pub fn Fn(Span:Span, Source:&str) -> Option<(usize, usize)> {
	let Start = Span.start();

	let End = Span.end();

	let StartByte = LineColToByte(Source, Start.line, Start.column)?;

	let EndByte = LineColToByte(Source, End.line, End.column)?;

	match StartByte == 0 && EndByte == 0 {
		true => None,

		false => Some((StartByte, EndByte)),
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
