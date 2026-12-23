//! # Codegen::Eliminated: inline generated text before it is compared or written
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Text:&str, Producer:&str) -> Type<String>`: run
//!   `Eliminate::Emit::Form_Checked(At, Text, TypeCheck::Counts, Producer)` and
//!   return the inlined, formatted and provenance-stamped text.
//! - `Stage`: the codegen half of the generation effect interpreter's single
//!   write stage: `Write` and `Changed` form and stamp through `Eliminated::Fn`
//!   (`Eliminate::Emit::Form_Checked`), which gates `.ts` through the shared
//!   tsrs `Syntactic::TypeScript::Validate::Gate`; the stage additionally gates
//!   `.mts`/`.cts` through `Table::Validate_At` (OXC parse plus the tsrs
//!   `TypeCheck::Gate`) and `.tsx` through `TypeCheck::Gate` before comparing
//!   or writing, and then either writes through `Hosted::File::WriteChanged` or
//!   compares the formed bytes; `Delete` removes one file.
//! - `MUST` dispatch on `At`'s extension through the `Eliminate` library, never
//!   on a local extension list (mechanism: `Eliminate::Source::Fn`).
//! - Refuses a parse failure as `Enum::Manifest` naming `At` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `Fn` does not write or compare; `Stage` owns the write and compare
//!   decision for the effect interpreter.
//! - `Stage` does not type-check Rust, JSON, Markdown, JavaScript or JSX; the
//!   TypeScript extensions pass through the tsrs gate and JavaScript keeps the
//!   `Eliminate` error-count guard.
//! - `Fn` validates only through the script error-count guard
//!   (`TypeCheck::Counts`) plus the `.ts` gate inside `Eliminate::Emit`;
//!   `Stage` additionally validates `.mts`/`.cts` through `Table::Validate_At`
//!   and `.tsx` through `TypeCheck::Gate`, so each TypeScript extension passes
//!   the gate once.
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
	match Eliminate::Emit::Form_Checked(
		At,
		Text,
		crate::TypeCheck::Counts,
		Producer,
	) {
		Ok(Done) => Ok(Done),

		Err(Cause) => {
			Err(Enum::Manifest(format!("eliminate {}: {Cause}", At.display())))
		},
	}
}

/// The codegen write stage for `Generation::Effect::Apply`.
pub struct Stage;

impl Store::Generation::Effect::Apply::Stage for Stage {
	fn Write(
		&self,

		At:&Path,

		Bytes:&[u8],

		Producer:&str,
	) -> Result<bool, String> {
		let Final = Prepare(At, Bytes, Producer)?;

		Hosted::File::WriteChanged::Fn(At, &Final)
			.map_err(|Why| format!("{}: {Why}", At.display()))
	}

	fn Changed(
		&self,

		At:&Path,

		Bytes:&[u8],

		Producer:&str,
	) -> Result<bool, String> {
		let Final = Prepare(At, Bytes, Producer)?;

		let Existing = match std::fs::read(At) {
			Ok(Existing) => Some(Existing),

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => None,

			Err(Cause) => {
				return Err(format!("{}: {Cause}", At.display()));
			},
		};

		Ok(match Existing {
			Some(Existing) => Existing != Final.as_bytes(),

			None => true,
		})
	}

	fn Delete(&self, At:&Path) -> Result<bool, String> {
		match std::fs::remove_file(At) {
			Ok(()) => Ok(true),

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
				Ok(false)
			},

			Err(Cause) => Err(format!("{}: {Cause}", At.display())),
		}
	}
}

/// Form, stamp and (for TypeScript extensions) tsrs-validate one generated
/// text before it is compared or written.
fn Prepare(At:&Path, Bytes:&[u8], Producer:&str) -> Result<String, String> {
	let Text = String::from_utf8_lossy(Bytes);

	let Final = Fn(At, &Text, Producer).map_err(|Each| format!("{Each}"))?;

	Validate_Script(At, &Final)?;

	Ok(Final)
}

/// Type-check one generated TypeScript text through the shared tsrs gate.
fn Validate_Script(At:&Path, Text:&str) -> Result<(), String> {
	match Eliminate::Language::Of(At) {
		Some(Eliminate::Language::Enum::TS) => {
			// `.ts` is already gated inside `Eliminate::Emit::Transform`; only
			// the other TypeScript extensions need the stage's gate here, so
			// the gate runs once per write.
			if At.extension().and_then(|Each| Each.to_str()) == Some("ts") {
				return Ok(());
			}

			crate::Codegen::Table::Validate_At(
				"Generation::Effect::Write",
				At,
				Text,
			)
			.map(|_| ())
			.map_err(|Each| format!("{Each}"))
		},

		Some(Eliminate::Language::Enum::TSX) => {
			crate::TypeCheck::Gate("Generation::Effect::Write", Text, At)
				.map_err(|Each| format!("{Each}"))
		},

		_ => Ok(()),
	}
}
