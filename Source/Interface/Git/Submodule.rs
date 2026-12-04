//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Git/Submodule.rs
//=============================================================================//
// Module: Submodule
//
// Brief Description: One submodule a repository declares.
//
// WHY THIS EXISTS:
// ================
//
// A declaration and a checkout are two different facts. `.gitmodules` is
// committed, so a clone always carries the declaration; the repository
// underneath it exists only once the submodule has been initialised. A
// report that conflates them either claims a submodule is present when it
// is not, or refuses to run on a tree that is merely incomplete.
//
// WHAT IT REFUSES:
// ================
//
// - A single presence flag: `Initialised` says whether there is a
//   repository on disk, and a declaration without one is still reported.
// - An absent URL: a declared submodule always names a remote, so the URL
//   is a string and never an option at this boundary.
// - A resolved path: the path stays relative to the work tree that
//   declares it, because that is how `.gitmodules` states it.
//=============================================================================//

use std::path::PathBuf;

/// One submodule a repository declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submodule {
	/// The section name the declaration uses.
	pub Name:String,

	/// The path, relative to the work tree that declares it.
	pub Path:PathBuf,

	/// The remote the submodule is cloned from.
	pub Url:String,

	/// Whether git ignores this submodule's changes.
	pub Ignored:bool,

	/// Whether the submodule has a repository of its own on disk.
	pub Initialised:bool,
}
