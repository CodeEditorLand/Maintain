//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Format/Outcome.rs
//=============================================================================//
// Module: Outcome
//
// Brief Description: The record of one pass over one file.
//
// WHY THIS EXISTS:
// ================
//
// A run that reports "nothing changed" because it silently skipped a file
// it could not read is worse than a run that fails, so the two answers a
// pass can give - it rewrote the file, or it left it alone - are recorded
// per file instead of being folded into a count. `Skipped` is the third
// answer and it is not an error: a binary file, a file that is not UTF-8
// text and a file the pass has nothing to say about are all reasons to
// leave a file untouched, and a reader is owed the difference between that
// and a pass that never ran.
//
// WHAT IT REFUSES:
// ================
//
// - A message: the reason a file was skipped is the pass's business, and a
//   free-form string here would become a second log.
// - A duration: a formatter is measured by what it wrote, not by how long
//   it took.
// - A count: one outcome is one file, so the tally is the caller's.
//=============================================================================//

use std::path::PathBuf;

use crate::Interface::Format::Kind::Kind;

/// The record of one pass over one file.
#[derive(Debug, Clone)]
pub struct Outcome {
	/// The file the pass read.
	pub Path:PathBuf,

	/// The pass that read it.
	pub Kind:Kind,

	/// Whether the pass rewrote the file.
	pub Changed:bool,

	/// Whether the pass left the file alone because it is not its text.
	pub Skipped:bool,
}
