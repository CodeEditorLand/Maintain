//! # Codegen::Emit: one artefact a generator wrote, or would write
//!
//! ## Contract
//!
//! - `Struct`: one artefact, its `Path` and whether its bytes `Changed`.
//! - `MUST` carry only the path and the change answer (mechanism: two-field
//!   struct).
//! - Refuses a count, a message or write behaviour: none has a field
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Does not tally emits, explain why a file did not change, or write
//!   anything; the renderer and the generator own those.
//!
//! Because: the dry run and the real run report through one renderer, so
//! both need the same path-plus-changed pair.

use std::path::PathBuf;

/// One artefact a generator wrote, or would write.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The file the generator wrote, or would write.
	pub Path:PathBuf,

	/// Whether the bytes on disk differ from the bytes the run produced.
	pub Changed:bool,
}
