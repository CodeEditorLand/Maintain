//! # Codegen::Emit: one artefact a generator wrote, or would write
//!
//! ## Contract
//!
//! - `Struct`: one artefact, its `Path` and whether its bytes `Changed`.
//! - `Apply(Effect, DryRun, Store) -> Type<Effect::Apply::Outcome>`: run one
//!   `Store::Generation::Effect::Enum` through `Effect::Apply::Fn` with the
//!   `Eliminated::Stage`; a dry run compares without writing.
//! - `Write(At, Text, Producer, DryRun, Store) -> Type<Struct>`: build the
//!   `Write` effect for `Text` at `At` and apply it through `Apply`, so the
//!   single Eliminate stage stamps provenance, gates `.ts` through
//!   `Eliminate::Emit` (task-248), gates `.mts`/`.cts` through
//!   `Table::Validate_At` and `.tsx` through `TypeCheck::Gate`, and compares
//!   bytes.
//! - `MUST` carry only the path and the change answer (mechanism: two-field
//!   struct).
//! - Refuses a count, a message or write behaviour: none has a field
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - `Struct` does not tally emits, explain why a file did not change, or write
//!   anything; the renderer and the generator own those.
//! - `Apply`/`Write` do not render text, choose a path or implement the write
//!   stage; the generator, `Eliminated::Stage` and `Eliminate::Emit` own those.
//!
//! Because: the dry run and the real run report through one renderer, so
//! both need the same path-plus-changed pair.

use std::path::{Path, PathBuf};

use Store::Generation::Effect;

use crate::Runtime::Error::{Enum, Result::Type};

/// One artefact a generator wrote, or would write.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The file the generator wrote, or would write.
	pub Path:PathBuf,

	/// Whether the bytes on disk differ from the bytes the run produced.
	pub Changed:bool,
}

/// Apply one generation effect through the codegen write stage.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming the invalid effect, parse or stage refusal.
pub fn Apply(
	Effect:&Effect::Enum,

	DryRun:bool,

	Store:Option<&Path>,
) -> Type<Effect::Apply::Outcome> {
	Effect::Apply::Fn(Effect, DryRun, Store, &crate::Codegen::Eliminated::Stage)
		.map_err(|Why| Enum::Manifest(format!("generation effect: {Why}")))
}

/// Build the `Write` effect for `Text` at `At` and apply it.
///
/// # Errors
///
/// Returns `Enum::Manifest` naming the invalid effect, parse or write refusal.
pub fn Write(
	At:&Path,

	Text:&str,

	Producer:&str,

	DryRun:bool,

	Store:Option<&Path>,
) -> Type<Struct> {
	let Effect = Effect::Enum::Write {
		Path:At.display().to_string(),

		Bytes:Text.as_bytes().to_vec(),

		Producer:Producer.to_string(),
	};

	let Outcome = Apply(&Effect, DryRun, Store)?;

	Ok(Struct { Path:At.to_path_buf(), Changed:Outcome.Changed })
}
