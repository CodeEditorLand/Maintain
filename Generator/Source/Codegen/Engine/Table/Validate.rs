//! # Codegen::Engine::Table::Validate: parse and type-check emitted TypeScript
//!
//! ## Contract
//!
//! - `Fn(Label:&str, Text:&str) -> Type<String>`: read the emitted TypeScript
//!   through the TypeScript machine (OXC parse plus declaration collisions),
//!   then type-check it through `TypeCheck::Gate` (the shared in-process tsrs
//!   session with an in-memory overlay and `--noEmit`) and return the original
//!   text unchanged when both pass.
//! - Refuses invalid TypeScript as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Uses a virtual path under `Element/Maintain/Configuration/Generated`;
//!   `ValidateAt::Fn` owns the path-aware form.
//! - The shared write stage gates every changed `.ts` output once at its real
//!   path; this validator serves a directly written artifact such as the
//!   authored `ReversePolicy.ts` section and explicit validation, not a
//!   redundant generator pre-check.

/// Parse and type-check emitted TypeScript through the TypeScript machine and
/// return the original text unchanged when both pass.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming `Label` and the parser or tsrs diagnostics
/// when the emitted TypeScript does not parse or type-check.
pub fn Fn(Label: &str, Text: &str) -> ErrorResultType<String> {
	let Name: String = Label
		.chars()
		.map(|Each| {
			match Each.is_ascii_alphanumeric() || Each == '_' || Each == '-' {
				true => Each,

				false => '_',
			}
		})
		.collect();

	let Virtual = PathBuf::from("Element/Maintain/Configuration/Generated")
		.join(format!("{Name}.ts"));

	super::ValidateAt::Fn(Label, &Virtual, Text)
}

use std::path::PathBuf;

use crate::Runtime::Error::Result::ErrorResultType;
