//! # Codegen::Engine::Emit::Write: build the `Write` effect and apply it
//!
//! ## Contract
//!
//! - `Fn(At, Text, Producer, DryRun, Store) -> Type<Struct>`: build the `Write`
//!   effect for `Text` at `At` and apply it through `Apply`, so the single
//!   Eliminate stage stamps provenance, gates `.ts` through
//!   `Eliminate::Stage::Emit::Form::Fn`, gates `.mts`/`.cts` through
//!   `Table::Validate_At` and `.tsx` through `TypeCheck::Gate`, and compares
//!   bytes.
//! - `Bytes(At, Bytes, Producer, DryRun, Store) -> Type<Struct>`: the same for
//!   an owned byte buffer moved into the effect without copying; `Fn`
//!   delegates here with the text bytes.
//! - `MUST` carry only the path and the change answer (mechanism: two-field
//!   `Struct`).
//! - Refuses an invalid effect, parse or write refusal as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not render text or choose a path; the generator owns those.
//! - Does not implement the write stage; `Eliminated::Stage` and
//!   `Eliminate::Stage::Emit::Form::Fn` own those.

/// Build the `Write` effect for `Text` at `At` and apply it.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming the invalid effect, parse or write refusal.
pub fn Fn(
	At:&Path,

	Text:&str,

	Producer:&str,

	DryRun:bool,

	Store:Option<&Path>,
) -> Type<super::Struct::Struct> {
	Bytes(At, Text.as_bytes().to_vec(), Producer, DryRun, Store)
}

/// Build the `Write` effect for an owned byte buffer at `At` and apply it.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming the invalid effect, parse or write refusal.
pub fn Bytes(
	At:&Path,

	Bytes:Vec<u8>,

	Producer:&str,

	DryRun:bool,

	Store:Option<&Path>,
) -> Type<super::Struct::Struct> {
	let Effect = Effect::Enum::Write {
		Path:At.display().to_string(),

		Bytes,

		Producer:Producer.to_string(),
	};

	let Outcome = super::Apply::Fn(&Effect, DryRun, Store)?;

	Ok(super::Struct::Struct { Path:At.to_path_buf(), Changed:Outcome.Changed })
}

/// The one provenance header for a generated output path.
pub fn Header(
	At:&Path,

	Generator:&Hosted::Provenance::Emit::Generator,
) -> String {
	Generator.Banner_At(At)
}

/// Build the canonical `Land.Certificate/1` envelope through the shared
/// provenance emitter.
pub fn Certificate(
	Generator:&Hosted::Provenance::Emit::Generator,

	Input:&Hosted::Derivation::Key,

	Dependencies:&[Hosted::Derivation::Dependency],
) -> Hosted::Derivation::Certificate {
	Hosted::Provenance::Emit::Draft(Generator, Input, Dependencies)
}

/// Render one certificate as canonical `Land.Certificate/1` JSON.
///
/// # Errors
///
/// Returns a message when the certificate cannot be serialized.
pub fn Certificate_JSON(
	Certificate:&Hosted::Derivation::Certificate,
) -> Result<String, String> {
	Hosted::Provenance::Emit::JSON(Certificate)
}

use std::path::Path;

use Store::Build::Generation::Effect;

use crate::Runtime::Error::{Enum, Result::Type};
