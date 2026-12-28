//! # Format::Rule::Blank::Rust::Use::Open: Whether `Line` opens a `use` block.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Line` opens a `use` block.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust::Use`; the parent module owns the
//!   shared contract.

/// Whether `Line` opens a `use` block.
pub fn Fn(Line:&str) -> bool {

	let Rest = M!(Take_Some_Or(
		Line.trim_start().strip_prefix("use"),

		Rest,

		return false
	));

	match Rest.chars().next() {
		Some(Character) => Character.is_whitespace(),

		None => false,
	}
}
