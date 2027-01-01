//! # Format::Exclusion::Suffix: whether the walk prunes a directory suffix
//!
//! ## Contract
//!
//! - `Fn(Parts) -> bool`: whether `Parts` ends with any `Suffix` segment list of any
//!   `Source::Rules()` row.
//!
//! ## Limits
//!
//! - One predicate over the one descriptor; it owns no suffix list.

/// Whether `Parts` ends with a declared exclusion suffix.
pub fn Fn(Parts:&[String]) -> bool {

	for Rule in super::Source::Rules() {
		for Each in Rule.Suffix {
			if Parts.len() < Each.len() {
				continue;
			}

			let Start = Parts.len() - Each.len();

			match Each
				.iter()
				.enumerate()
				.all(|(Index, Name)| Parts[Start + Index] == *Name)

			{
				true => return true,

				false => {},
			}
		}
	}

	false
}
