//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Format/Target.rs
//=============================================================================//
// Module: Target
//
// Brief Description: One file and the one pass that owns it.
//
// WHY THIS EXISTS:
// ================
//
// The walk answers two questions per file - which formatter owns it, and
// whether the line-ending rule applies - and the answer is a pair, not a
// file. Holding the pair means a pass is handed exactly the files it owns,
// so no formatter filters a shared list and none of them can format a file
// another one already claimed. A file therefore appears once per pass that
// applies to it, and never twice for the same pass.
//
// WHAT IT REFUSES:
// ================
//
// - A relative path: the walk resolves it once, so a pass never guesses a
//   root and never joins a spelling of its own.
// - A second kind: a target names one pass, so a batch handed to a program
//   cannot mix languages.
// - A status: whether the file changed is the outcome's business, not the
//   target's.
//=============================================================================//

use std::path::PathBuf;

use crate::Interface::Format::Kind::Kind;

/// One file and the one pass that owns it.
#[derive(Debug, Clone)]
pub struct Target {
	/// The file the walk resolved.
	pub Path:PathBuf,

	/// The pass that owns it.
	pub Kind:Kind,
}
