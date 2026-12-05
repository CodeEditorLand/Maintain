
//! # Codegen::Emit: one artefact a generator wrote, or would write
//!
//! ## What this is
//!
//! The path of one file and whether its bytes changed, which is the whole of
//! what a generator reports.
//!
//! ## Why it exists
//!
//! Every generator answers the same two questions per artefact: which file,
//! and did its bytes change. `--DryRun` exists so that answer can be read
//! before anything is touched, and a run that rewrote nothing must say so
//! instead of claiming work it did not do. Holding the path and the answer
//! together means the dry run and the real run print through one renderer.
//!
//! ## What it refuses
//!
//! - A count: one emit is one file, so the tally is the renderer's.
//! - A message: the reason a file did not change is the generator's
//!   business, and a free-form string here would become a second log.
//! - Behaviour: this file states one artefact, never how it was written.

use std::path::PathBuf;

/// One artefact a generator wrote, or would write.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The file the generator wrote, or would write.
	pub Path:PathBuf,

	/// Whether the bytes on disk differ from the bytes the run produced.
	pub Changed:bool,
}
