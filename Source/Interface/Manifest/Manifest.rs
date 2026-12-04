//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Manifest/Manifest.rs
//=============================================================================//
// Module: Manifest
//
// Brief Description: One manifest the policy lets the pass see.
//
// WHY THIS EXISTS:
// ================
//
// A manifest is more than a path. A report has to say where it sits in the
// tree, which ecosystem owns it, and whether it lies inside the vendored
// fork boundary, because a write decides differently in each case. Holding
// those four facts together means a verb is handed one value and cannot
// recompute the scope from the path and disagree with the discovery that
// produced it.
//
// WHAT IT REFUSES:
// ================
//
// - A relative path: the path is absolute, so a verb can open it from any
//   working directory.
// - A scope spelling: the scope is the directory relative to the Land root
//   with forward slashes, decided once at discovery, never re-derived.
// - A guess at the boundary: `Dependent` is recorded by discovery, so no
//   later verb decides for itself whether a path is vendored.
//=============================================================================//

use std::path::PathBuf;

use crate::Interface::Manifest::Kind::Kind;

/// One manifest the policy lets the pass see.
#[derive(Debug, Clone)]
pub struct Manifest {
	/// The absolute path of the manifest file.
	pub Path:PathBuf,

	/// The absolute directory that owns the manifest.
	pub Dir:PathBuf,

	/// The directory relative to the Land root, with forward slashes.
	pub Scope:String,

	/// Which ecosystem owns the file.
	pub Kind:Kind,

	/// Whether the file sits inside the vendored fork tree.
	pub Dependent:bool,
}
