//! # Format::Rule::Blank::Rust::Module::Open: Whether `Line` opens a module body.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Line` opens a module body.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust::Module`; the parent module owns
//!   the shared contract.

/// Whether `Line` opens a module body.
pub fn Fn(Line:&str) -> bool {

	let Trimmed = Line.trim();

	let Rest = M!(Let_Some(Trimmed.strip_suffix('{'), Rest, {
		return false;
	}));

	let Rest =
		crate::Format::Rule::Blank::Rust::Support::Rule::Module::Visibility::Fn(
			Rest.trim_end().trim_start(),
		);

	let Rest = M!(Let_Some(Rest.strip_prefix("mod"), Rest, {
		return false;
	}));

	match Rest.chars().next() {
		Some(Character) => Character.is_whitespace(),

		None => false,
	}
}
