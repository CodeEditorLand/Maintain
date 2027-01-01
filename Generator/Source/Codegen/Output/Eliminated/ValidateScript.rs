//! # Codegen::Output::Eliminated::ValidateScript: type-check one generated TypeScript text
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Text:&str) -> Result<(), String>`: type-check one generated
//!   TypeScript text through the shared tsrs gate; `.ts` is already gated
//!   inside `Eliminate::Stage::Emit::Form::Fn`, `.mts`/`.cts` pass through
//!   `Table::ValidateAt` and `.tsx` through `TypeCheck::Gate`.
//!
//! ## Limits
//!
//! - Does not type-check Rust, JSON, Markdown, JavaScript or JSX.

/// Type-check one generated TypeScript text through the shared tsrs gate.
pub fn Fn(At: &Path, Text: &str) -> Result<(), String> {
	match Eliminate::Contract::Language::Of::Fn(At) {
		Some(Eliminate::Contract::Language::ContractLanguage::TS) => {
			// `.ts` is already gated inside
			// `Eliminate::Stage::Emit::Form::Transform::Fn`; only
			// the other TypeScript extensions need the stage's gate here, so
			// the gate runs once per write.
			if At.extension().and_then(|Each| Each.to_str()) == Some("ts") {
				return Ok(());
			}

			M!((crate::Codegen::Engine::Table::ValidateAt::Fn(
				"Generation::Effect::Write",

				At,

				Text,
			)
			.map(|_| ())) |> Text)
		},

		Some(Eliminate::Contract::Language::ContractLanguage::TSX) => {
			M!((crate::TypeCheck::Gate("Generation::Effect::Write", Text, At)) |> Text)
		},

		_ => Ok(()),
	}
}

use std::path::Path;
