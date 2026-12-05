//! # Eliminate::Transform::Patch::Apply: apply the range list
//!
//! ## What this is
//!
//! Walk a sorted list of non-overlapping ranges, copying the untouched bytes
//! and substituting each range's replacement text.
//!
//! ## Why it exists
//!
//! One pass over the source is enough because the list is sorted and
//! disjoint. Every failure returns `None` rather than a partly spliced
//! string, which is what keeps the caller's fallback honest.
//!
//! ## What it refuses
//!
//! - An inverted range: start beyond end is rejected.
//! - An overlapping range: a range starting before the cursor is rejected.
//! - An out-of-bounds range: an end beyond the source is rejected.

use super::Struct;

/// Apply the ranges, or report that the list is not usable.
pub fn Fn(Source:&str, Patches:&[Struct]) -> Option<String> {
	match Patches.is_empty() {
		true => return Some(Source.to_string()),

		false => {},
	}

	let Bytes = Source.as_bytes();

	let mut Result = String::with_capacity(Source.len());

	let mut Cursor = 0usize;

	for Edit in Patches {
		match Edit.Start > Edit.End || Edit.End > Bytes.len() {
			true => return None,

			false => {},
		}

		match Edit.Start < Cursor {
			true => return None,

			false => {},
		}

		// Copy the bytes this range does not touch.
		Result.push_str(&Source[Cursor..Edit.Start]);

		// Then the replacement, which may be empty.
		Result.push_str(&Edit.Replacement);

		Cursor = Edit.End;
	}

	// Copy the tail after the last range.
	Result.push_str(&Source[Cursor..]);

	Some(Result)
}
