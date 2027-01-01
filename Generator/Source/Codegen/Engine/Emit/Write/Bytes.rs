//! # Codegen::Engine::Emit::Write::Bytes: build the `Write` effect from an owned byte buffer and apply it
//!
//! ## Contract
//!
//! - `Fn(At, Bytes, Producer, DryRun, Store) -> Type<Struct>`: build the
//!   `Write` effect for the owned `Bytes` at `At` and apply it through `Apply`,
//!   moving the buffer into the effect without copying; the single Eliminate
//!   stage stamps provenance, gates `.ts`/`.mts`/`.cts`/`.tsx`, and compares
//!   bytes.
//! - `MUST` carry only the path and the change answer (mechanism: two-field
//!   `Struct`).
//! - Refuses an invalid effect, parse or write refusal as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not render bytes or choose a path; the generator owns those.
//! - Does not implement the write stage; `Eliminated::Stage` and
//!   `Eliminate::Stage::Emit::Form::Fn` own those.

/// Build the `Write` effect for an owned byte buffer at `At` and apply it.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming the invalid effect, parse or write refusal.
pub fn Fn(
	At: &Path,

	Bytes: Vec<u8>,

	Producer: &str,

	DryRun: bool,

	Store: Option<&Path>,
) -> ErrorResultType<super::super::Struct::EngineEmit> {
	let Effect = Effect::GenerationEffect::Write {
		Path: At.display().to_string(),

		Bytes,

		Producer: Producer.to_string(),
	};

	let Outcome = super::super::Apply::Fn(&Effect, DryRun, Store)?;

	Ok(super::super::Struct::EngineEmit {
		Path: At.to_path_buf(),
		Changed: Outcome.Changed,
	})
}

use std::path::Path;

use Store::Build::Generation::Effect;

use crate::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
