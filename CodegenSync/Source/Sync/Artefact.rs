//! # CodegenSync::Sync::Artefact: one rendered artefact before the write decision
//!
//! ## Contract
//!
//! - `SyncArtefact`: one rendered artefact before the write decision, its
//!   `Path` and `Text`.

/// One rendered artefact before the write decision.
#[derive(Debug, Clone)]
pub struct SyncArtefact {
	/// The destination the generator would write.
	pub Path: PathBuf,

	/// The rendered text, before inlining and provenance stamping.
	pub Text: String,
}

use std::path::PathBuf;
