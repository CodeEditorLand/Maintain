//! # Release::Member: one workspace member that declares its own version
//!
//! ## Contract
//!
//! - `Struct { Path, Name, Version }`: one workspace member manifest a release
//!   would rewrite, the package name it declares, and the version it holds
//!   before the release.
//!
//! ## Limits
//!
//! - Does not resolve a version or check it against a registry.
//! - Does not represent a directory; `Path` is the manifest file.
//! - Does not count members; the caller counts the rows.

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

use std::path::PathBuf;
