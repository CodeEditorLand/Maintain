//! # Codegen::Engine::Table::ValidateAt: parse and type-check emitted TypeScript at a path
//!
//! ## Contract
//!
//! - `Fn(Label:&str, At:&Path, Text:&str) -> Type<String>`: type-check the text
//!   as if it were written at `At` so relative imports resolve against the real
//!   target directory.
//! - Refuses invalid TypeScript as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not write or compare files; it validates the given text only.

/// Parse and type-check emitted TypeScript as if it were written at `At`.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming `Label` and the parser or tsrs diagnostics
/// when the emitted TypeScript does not parse or type-check.
pub fn Fn(Label: &str, At: &Path, Text: &str) -> ErrorResultType<String> {
	Syntactic::TypeScript::Machine::Entry::Read::Fn(Text).map_err(|Each| {
		RuntimeErrorEnum::Manifest(format!(
			"{Label}: generated TypeScript does not parse: {Each}"
		))
	})?;

	crate::TypeCheck::Gate(Label, Text, At)
		.map_err(RuntimeErrorEnum::Manifest)?;

	Ok(Text.to_string())
}

use std::path::Path;

use crate::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
