//! # Format::Rule::Blank::Rust::Macro::Open: Whether `Line` opens a macro invocation with a brace body.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Line` opens a macro invocation with a brace body.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust::Macro`; the parent module owns the
//!   shared contract.

/// Whether `Line` opens a macro invocation with a brace body.
pub fn Fn(Line:&str) -> bool {

	let Trimmed = Line.trim_end();

	let Rest = M!(Let_Some(Trimmed.strip_suffix('{'), Rest, {
		return false;
	}));

	Rest.trim_end().ends_with('!')
}
