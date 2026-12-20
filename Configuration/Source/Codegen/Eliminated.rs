//! # Codegen::Eliminated: inline generated text before it is compared or written
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Text:&str) -> Type<String>`: run
//!   `Eliminate::Source::Checked(Text, At, Options::Struct::Default(),
//!   TypeCheck::Counts)` and return the inlined text, or `Text` unchanged when
//!   no binding moved.
//! - `MUST` dispatch on `At`'s extension through the `Eliminate` library, never
//!   on a local extension list (mechanism: `Eliminate::Source::Fn`).
//! - Refuses a parse failure as `Enum::Manifest` naming `At` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not write or compare; `Table::Write`/`Table::Differs` own those.
//! - Does not format the text; the generators render formatted output.
//!
//! Because: generated text is inlined once before it is diffed and written, so
//! the on-disk bytes and the changed answer agree and no later pass has to
//! detect generated files.

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};

/// Inline the generated text for the path it will be written to.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the text does not parse.
pub fn Fn(At:&Path, Text:&str) -> Type<String> {
	match Eliminate::Source::Checked(
		Text,
		&At.to_string_lossy(),
		&Eliminate::Options::Struct::Default(),
		crate::TypeCheck::Counts,
	) {
		Ok(Some(Done)) => Ok(Done),

		Ok(None) => Ok(Text.to_string()),

		Err(Cause) => {
			Err(Enum::Manifest(format!("eliminate {}: {Cause}", At.display())))
		},
	}
}
