//! # Codegen::Output::Eliminated::Fn: inline generated text for its destination
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Text:&str, Producer:&str) -> Type<String>`: run
//!   `Eliminate::Stage::Emit::Form::Checked::Fn(At, Text, TypeCheck::Counts,
//!   Producer)` and return the inlined, formatted and provenance-stamped text.
//! - `MUST` dispatch on `At`'s extension through the `Eliminate` library, never
//!   on a local extension list (mechanism: `Eliminate::Stage::Source::Fn`).
//! - Refuses a parse failure as `Enum::Manifest` naming `At` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `Fn` does not write or compare; `Stage` owns the write and compare
//!   decision for the effect interpreter.
//! - `Fn` validates only through the script error-count guard
//!   (`TypeCheck::Counts`) plus the `.ts` gate inside
//!   `Eliminate::Stage::Emit::Form::Fn`.

/// Inline the generated text for the path it will be written to.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the text does not parse.
pub fn Fn(At: &Path, Text: &str, Producer: &str) -> ErrorResultType<String> {
	match Eliminate::Stage::Emit::Form::Checked::Fn(
		At,
		Text,
		crate::TypeCheck::Counts,
		Producer,
	) {
		Ok(Done) => Ok(Done),

		Err(Cause) => {
			Err(RuntimeErrorEnum::Manifest(format!(
				"eliminate {}: {Cause}",
				At.display()
			)))
		},
	}
}

use std::path::Path;

use crate::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
