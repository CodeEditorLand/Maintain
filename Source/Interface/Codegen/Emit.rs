//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Codegen/Emit.rs
//=============================================================================//
// Module: Emit
//
// Brief Description: One artefact a generator wrote, or would write.
//
// WHY THIS EXISTS:
// ================
//
// Every generator answers the same two questions per artefact: which file,
// and did its bytes change. `--dry-run` exists so that answer can be read
// before anything is touched, and a run that rewrote nothing must say so
// instead of claiming work it did not do. Holding the path and the answer
// together means the dry run and the real run print through one renderer.
//
// WHAT IT REFUSES:
// ================
//
// - A count: one emit is one file, so the tally is the renderer's.
// - A message: the reason a file did not change is the generator's
//   business, and a free-form string here would become a second log.
// - Behaviour: this file states one artefact, never how it was written.
//=============================================================================//

use std::path::PathBuf;

/// One artefact a generator wrote, or would write.
#[derive(Debug, Clone)]
pub struct Emit {
	/// The file the generator wrote, or would write.
	pub Path:PathBuf,

	/// Whether the bytes on disk differ from the bytes the run produced.
	pub Changed:bool,
}
