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
//! - A range that splits a UTF-8 code point: rejected, because the splice would
//!   panic on the slice rather than report the mistake.
//! - Two insertions at one point, or an insertion touching a replacement:
//!   rejected, because their order would be the caller's array order rather
//!   than a stated one.
//!
//! Implementation detail: this kernel validates what it can see. It does not
//! carry the bytes the caller expected at each range, so a range that has
//! drifted still applies; the Rest kernel does carry them and is the stricter
//! reference. Sharing one kernel is the follow-up, not a second copy of this
//! one.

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

	let mut Previous:Option<&Struct> = None;

	for Edit in Patches {
		match Edit.Start > Edit.End || Edit.End > Bytes.len() {
			true => return None,

			false => {},
		}

		match Source.is_char_boundary(Edit.Start)
			&& Source.is_char_boundary(Edit.End)
		{
			true => {},

			false => return None,
		}

		match Edit.Start < Cursor {
			true => return None,

			false => {},
		}

		match Previous {
			Some(Before) => {
				let Touches = Before.End == Edit.Start;

				let EitherIsInsertion =
					Before.Start == Before.End || Edit.Start == Edit.End;

				match Touches && EitherIsInsertion {
					true => return None,

					false => {},
				}
			},

			None => {},
		}

		// Copy the bytes this range does not touch.
		Result.push_str(&Source[Cursor..Edit.Start]);

		// Then the replacement, which may be empty.
		Result.push_str(&Edit.Replacement);

		Cursor = Edit.End;

		Previous = Some(Edit);
	}

	// Copy the tail after the last range.
	Result.push_str(&Source[Cursor..]);

	Some(Result)
}
