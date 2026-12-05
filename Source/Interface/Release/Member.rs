//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Release/Member.rs
//=============================================================================//
// Module: Member
//
// Brief Description: One workspace member that declares its own version.
//
// WHY THIS EXISTS:
// ================
//
// A release rewrites the manifests that state a version, and it has to say
// which ones those are before it writes: a member that inherits the
// workspace version is not edited at all, so the list of edited files is
// itself the answer to whether the run touched the right crates.
//
// WHAT IT REFUSES:
// ================
//
// - A resolution: the version is the one the manifest holds now, not the
//   one a registry or the workspace would prefer.
// - A directory: the path is the manifest, because that is what is written.
// - A count: the member is one row, and the caller counts the rows.
//=============================================================================//

use std::path::PathBuf;

/// One workspace member a release would rewrite.
#[derive(Debug, Clone)]
pub struct Member {
	/// The manifest the member declares itself in.
	pub Path:PathBuf,

	/// The package name the manifest declares.
	pub Name:String,

	/// The version the manifest holds before the release.
	pub Version:String,
}
