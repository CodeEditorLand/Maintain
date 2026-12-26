//! # Format::Context::Tree::Suffixed: Whether `Parts` ends with one of the generated suffixes.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Parts` ends with one of the generated suffixes.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Tree`; the parent module owns the shared
//!   contract.

/// Whether `Parts` ends with one of the generated suffixes.
pub fn Fn(Parts:&[String]) -> bool {

	for Each in crate::Format::Context::Tree::Suffix::Const {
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

	false
}
