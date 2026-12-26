//! # Repository::Read::Command::Run::Word::State: the word a report uses for a submodule
//!
//! ## Contract
//!
//! - `Fn(Initialised:bool) -> &'static str`: return `initialised` when true and
//!   `declared` when false.
//! - `MUST` return one of the two words (mechanism: exhaustive `match`).
//!
//! ## Limits
//!
//! - Does not distinguish any other state; a submodule is either initialised or
//!   declared.
//!
//! Because: `Submodules` carries the boolean precisely to keep the declaration
//! and the checkout apart, and one word keeps every reader saying the same
//! thing.

/// The word a report uses for a submodule's presence on disk.
pub fn Fn(Initialised:bool) -> &'static str {

	match Initialised {
		true => "initialised",

		false => "declared",
	}
}
