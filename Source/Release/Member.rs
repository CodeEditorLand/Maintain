//! # Release::Member: one workspace member that declares its own version
//!
//! ## What this is
//!
//! One manifest a release would rewrite: where it sits, the package name it
//! declares, and the version it holds before the release.
//!
//! ## Why it exists
//!
//! A release rewrites the manifests that state a version, and it has to say
//! which ones those are before it writes: a member that inherits the
//! workspace version is not edited at all, so the list of edited files is
//! itself the answer to whether the run touched the right crates.
//!
//! ## What it refuses
//!
//! - A resolution: the version is the one the manifest holds now, not the
//!   one a registry or the workspace would prefer.
//! - A directory: the path is the manifest, because that is what is written.
//! - A count: the member is one row, and the caller counts the rows.

use std::path::PathBuf;

/// One workspace member a release would rewrite.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The manifest the member declares itself in.
	pub Path:PathBuf,

	/// The package name the manifest declares.
	pub Name:String,

	/// The version the manifest holds before the release.
	pub Version:String,
}
