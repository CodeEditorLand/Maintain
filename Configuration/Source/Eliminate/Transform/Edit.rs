//! # Eliminate::Transform::Edit: validated byte-range edits
//!
//! ## What this is
//!
//! One edit is a byte span, the bytes expected there, and the bytes that
//! replace them. `Fn` applies an ordered, non-overlapping set in one pass and
//! returns the new text, or refuses the whole set.
//!
//! ## Why it exists
//!
//! The byte-preserving path edits the author's text by range. Carrying the
//! bytes the span must hold before the edit applies turns a stale offset into
//! a refusal instead of a corrupted file, and building the result from the
//! source between edits means one edit's replacement is never re-read as
//! source.
//!
//! ## What it refuses
//!
//! - A span outside the source or reversed.
//! - A span that splits a UTF-8 code point.
//! - An overlapping range.
//! - Bytes that differ from `Expected`.

/// One validated range edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The first byte of the span.
	pub Start:usize,

	/// The byte after the span.
	pub End:usize,

	/// The bytes the span must hold before the edit applies.
	pub Expected:String,

	/// The bytes that replace the span.
	pub Replacement:String,
}

/// Apply the edits in one pass, or refuse the whole set.
pub fn Fn(Source:&str, Edits:&[Struct]) -> Option<String> {
	let mut Sorted = Edits.to_vec();

	Sorted.sort_by_key(|Each| Each.Start);

	let Bytes = Source.as_bytes();

	let mut Result = String::with_capacity(Source.len());

	let mut Cursor = 0usize;

	for Each in &Sorted {
		match Each.Start > Each.End || Each.End > Bytes.len() {
			true => return None,

			false => {},
		}

		match Source.is_char_boundary(Each.Start)
			&& Source.is_char_boundary(Each.End)
		{
			true => {},

			false => return None,
		}

		match Each.Start < Cursor {
			true => return None,

			false => {},
		}

		match Source.get(Each.Start..Each.End) {
			Some(Found) if Found == Each.Expected.as_str() => {},

			_ => return None,
		}

		Result.push_str(&Source[Cursor..Each.Start]);

		Result.push_str(&Each.Replacement);

		Cursor = Each.End;
	}

	Result.push_str(&Source[Cursor..]);

	Some(Result)
}
