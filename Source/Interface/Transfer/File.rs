//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Transfer/File.rs
//=============================================================================//
// Module: File
//
// Brief Description: One file a transfer would carry.
//
// WHY THIS EXISTS:
// ================
//
// A copy is only worth making when the bytes differ, and the only honest
// proof of that is a comparison of the two files. Recording the answer
// beside the path means the plan says `copy` or `same` for every file
// before a single byte moves, so a run that reports nothing to do is a run
// that read both sides.
//
// WHAT IT REFUSES:
// ================
//
// - A timestamp: modification times do not prove two files hold the same
//   bytes, so they are never consulted.
// - A size: two files of equal length can still differ, so the comparison
//   is the whole content.
// - A decision: the file is described, and the caller decides what to do.
//=============================================================================//

use std::path::PathBuf;

/// One file a transfer would carry.
#[derive(Debug, Clone)]
pub struct File {
	/// The file in the source tree.
	pub Path:PathBuf,

	/// The path below the source root, which the destination mirrors.
	pub Relative:PathBuf,

	/// Whether the destination already holds these exact bytes.
	pub Same:bool,
}
