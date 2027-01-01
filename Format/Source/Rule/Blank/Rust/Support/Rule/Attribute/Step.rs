//! # Format::Rule::Blank::Rust::Attribute::Step: Track whether `Line` is inside an attribute list.
//!
//! ## Contract
//!
//! - `Fn`: Track whether `Line` is inside an attribute list.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust::Attribute`; the parent module owns
//!   the shared contract.

/// Track whether `Line` is inside an attribute list.
pub fn Fn(Open: bool, Line: &str) -> bool {
	let Trimmed = Line.trim();

	match Open {
		false => {
			match Trimmed.starts_with("#[") || Trimmed.starts_with("#![") {
				true => !Trimmed.contains(']'),

				false => false,
			}
		},

		true => {
			match Trimmed.starts_with(']') {
				true => false,

				false => true,
			}
		},
	}
}
