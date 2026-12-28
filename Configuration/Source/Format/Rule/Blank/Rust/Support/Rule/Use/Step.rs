//! # Format::Rule::Blank::Rust::Use::Step: Track whether `Line` is inside a `use` block.
//!
//! ## Contract
//!
//! - `Fn`: Track whether `Line` is inside a `use` block.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust::Use`; the parent module owns the
//!   shared contract.

/// Track whether `Line` is inside a `use` block.
pub fn Fn(State:&mut State::Struct, Line:&str) {

	if crate::Format::Rule::Blank::Rust::Support::Rule::Use::Open::Fn(Line) {
		State.InImport = true;
	}

	if State.InImport {
		State.Import +=
			crate::Format::Rule::Blank::Rust::Support::Rule::Use::Count::Fn(
				Line, '{',
			) - crate::Format::Rule::Blank::Rust::Support::Rule::Use::Count::Fn(
				Line, '}',
			);

		if State.Import <= 0 {
			State.InImport = false;

			State.Import = 0;
		}
	}
}

use crate::Format::Rule::Blank::State;
