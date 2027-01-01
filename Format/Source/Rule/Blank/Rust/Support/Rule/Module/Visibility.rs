//! # Format::Rule::Blank::Rust::Module::Visibility: `Line` without its leading visibility qualifier, or `Line` itself.
//!
//! ## Contract
//!
//! - `Fn`: `Line` without its leading visibility qualifier, or `Line` itself.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust::Module`; the parent module owns
//!   the shared contract.

/// `Line` without its leading visibility qualifier, or `Line` itself.
pub fn Fn(Line:&str) -> &str {

	let Rest = M!(Let_Some(Line.strip_prefix("pub"), Rest, {
		return Line;
	}));

	match Rest.chars().next() {
		Some('(') => {
			match Rest.find(')') {
				Some(Close) => Rest[Close + 1..].trim_start(),

				None => Line,
			}
		},

		Some(Character) => {
			match Character.is_whitespace() {
				true => Rest.trim_start(),

				false => Line,
			}
		},

		None => Line,
	}
}
