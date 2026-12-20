//! # Codegen::Eliminated: inline generated text before it is compared or written
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Text:&str, Producer:&str) -> Type<String>`: run
//!   `Eliminate::Emit::Render_Checked(Text, At, Options::Struct::Default(),
//!   TypeCheck::Counts, Producer)` and return the inlined, formatted and
//!   provenance-stamped text.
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
pub fn Fn(At:&Path, Text:&str, Producer:&str) -> Type<String> {
	match Eliminate::Emit::Render_Checked(
		At,
		Text,
		&Eliminate::Options::Struct::Default(),
		crate::TypeCheck::Counts,
		Producer,
	) {
		Ok(Done) => Ok(Done),

		Err(Cause) => {
			Err(Enum::Manifest(format!("eliminate {}: {Cause}", At.display())))
		},
	}
}