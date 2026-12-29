//! # Format::Rule::Blank::Rust::Read: Read one Rust line, reporting only the delimiters that are code.
//!
//! ## Contract
//!
//! - `Fn`: Read one Rust line, reporting only the delimiters that are code.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust`; the parent module owns the shared
//!   contract.

/// Read one Rust line, reporting only the delimiters that are code.
pub fn Fn(
	Line:&str,

	Mid:crate::Format::Rule::Blank::Rust::Support::Scan::Mid::Struct,
) -> (Scan::Struct, crate::Format::Rule::Blank::Rust::Support::Scan::Mid::Struct)
{
	let Chars:Vec<char> = Line.chars().collect();

	let Length = Chars.len();

	let mut Scanned = Scan::Struct { Block:Mid.Block, ..Default::default() };

	let mut Position = 0usize;

	let mut InDouble = Mid.Double;

	let mut InChar = false;

	let mut InRaw = Mid.Raw.is_some();

	let mut RawHash = Mid.Raw.unwrap_or(0);

	let mut Depth = Mid.Depth;

	while Position < Length {
		let Character = Chars[Position];

		if InDouble {
			if Character == '\\' {
				Position += 2;

				continue;
			}

			if Character == '"' {
				InDouble = false;
			}

			Position += 1;

			continue;
		}

		if InChar {
			if Character == '\\' {
				Position += 2;

				continue;
			}

			if Character == '\'' {
				InChar = false;
			}

			Position += 1;

			continue;
		}

		if InRaw {
			if Character == '"' {
				let mut Hashes = 0usize;

				let mut Next = Position + 1;

				while Next < Length && Chars[Next] == '#' {
					Hashes += 1;

					Next += 1;
				}

				if Hashes >= RawHash {
					InRaw = false;

					Position = Position + 1 + RawHash;
				} else {
					Position += 1;
				}

				continue;
			}

			Position += 1;

			continue;
		}

		if Depth > 0 {
			if Character == '/'
				&& Position + 1 < Length
				&& Chars[Position + 1] == '*'
			{
				Depth += 1;

				Position += 2;

				continue;
			}

			if Character == '*'
				&& Position + 1 < Length
				&& Chars[Position + 1] == '/'
			{
				Depth -= 1;

				if Depth == 0 {
					Scanned.Last = Some('/');
				}

				Position += 2;

				continue;
			}

			Position += 1;

			continue;
		}

		if Character == 'r' || Character == 'b' {
			let mut Start = Position;

			if Character == 'b'
				&& Position + 1 < Length
				&& Chars[Position + 1] == 'r'
			{
				Start += 1;
			}

			let mut Next = Start + 1;

			if Next < Length && Chars[Next] == 'r' {
				Next += 1;
			}

			let mut Count = 0usize;

			while Next < Length && Chars[Next] == '#' {
				Count += 1;

				Next += 1;
			}

			if Next < Length && Chars[Next] == '"' {
				InRaw = true;

				RawHash = Count;

				Position = Next + 1;

				continue;
			}
		}

		if Character == '"' {
			InDouble = true;

			Position += 1;

			continue;
		}

		if Character == '\'' {
			let mut Peek = Position + 1;

			if Peek < Length {
				if Chars[Peek] == '\\' {
					Peek += 2;

					if Peek < Length && Chars[Peek] == '\'' {
						InChar = true;

						Position += 1;

						continue;
					}
				} else if Chars[Peek] != '\'' {
					let mut Quote = None;

					let mut At = Peek + 1;

					while At < Length {
						if Chars[At] == '\'' {
							Quote = Some(At);

							break;
						}

						At += 1;
					}

					match Quote {
						Some(At) => {
							if At - Peek <= 2 {
								InChar = true;

								Position += 1;

								continue;
							}
						},

						None => {},
					}
				}
			}

			Scanned.Last = Some(Character);

			Position += 1;

			continue;
		}

		if Character == '/' && Position + 1 < Length {
			match Chars[Position + 1] {
				'/' => break,

				'*' => {
					Depth = 1;

					Position += 2;

					continue;
				},

				_ => {},
			}
		}

		match Character {
			'(' => Scanned.Paren += 1,

			')' => Scanned.Paren -= 1,

			'{' => Scanned.Brace += 1,

			'}' => Scanned.Brace -= 1,

			_ => {},
		}

		if !Character.is_whitespace() {
			Scanned.Last = Some(Character);
		}

		Position += 1;
	}

	Scanned.String = InDouble || InChar || InRaw;

	let Block = Depth > 0;

	Scanned.Block = Block;

	(
		Scanned,
		crate::Format::Rule::Blank::Rust::Support::Scan::Mid::Struct {
			Block,
			Depth,
			Double:InDouble,
			Raw:if InRaw { Some(RawHash) } else { None },
		},
	)
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Nested `/* /* */ */` comments stay open until the outer close.
	#[test]
	fn TracksNestedBlockCommentDepth() {
		let (_, After_Open) =
			Fn("\t/* outer", super::super::Mid::Struct::default());

		assert!(After_Open.Block);

		assert_eq!(After_Open.Depth, 1);

		let (_, After_Inner) = Fn("\t/* inner */", After_Open);

		assert!(After_Inner.Block, "the outer comment is still open");

		assert_eq!(After_Inner.Depth, 1);

		let (_, Still_Outer) = Fn("\tstill comment", After_Inner);

		assert!(Still_Outer.Block);

		let (Last, Closed) = Fn("\t*/", Still_Outer);

		assert!(!Closed.Block);

		assert_eq!(Closed.Depth, 0);

		assert_eq!(Last.Last, Some('/'));
	}

	/// An inline nested comment does not hide the code after its outer close.
	#[test]
	fn CodeAfterInlineNestedCommentIsRead() {
		let (Scanned, Mid) =
			Fn("let X = 1; /* a /* b */ c */ let Y = 2;", Default::default());

		assert!(!Mid.Block);

		assert_eq!(Mid.Depth, 0);

		assert_eq!(Scanned.Last, Some(';'));
	}
}

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Format::{
		Outcome,
		Rule::Blank::{Insert, Scan, State, Step},
		Target,
	},
};
