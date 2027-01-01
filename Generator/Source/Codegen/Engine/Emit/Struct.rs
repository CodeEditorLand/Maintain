//! # Codegen::Engine::Emit::Struct: one artefact a generator wrote, or would write
//!
//! ## Contract
//!
//! - `EngineEmit`: one artefact, its `Path` and whether its bytes `Changed`.
//! - `MUST` carry only the path and the change answer (mechanism: two-field
//!   struct).
//! - Refuses a count, a message or write behaviour: none has a field
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - `EngineEmit` does not tally emits, explain why a file did not change, or
//!   write anything; the renderer and the generator own those.

/// One artefact a generator wrote, or would write.
#[derive(Debug, Clone)]
pub struct EngineEmit {
	/// The file the generator wrote, or would write.
	pub Path: PathBuf,

	/// Whether the bytes on disk differ from the bytes the run produced.
	pub Changed: bool,
}

use std::path::PathBuf;
