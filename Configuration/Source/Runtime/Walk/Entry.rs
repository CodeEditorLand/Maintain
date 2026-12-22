//! # Walk::Entry: one directory entry the walk reached
//!
//! ## Contract
//!
//! - `Struct`: the facts a fence or visitor asks about: `Path`, `Relative`,
//!   `Name`, `Directory` and `File`.
//! - `Struct::Fn(<Path>, <Relative>, <Name>, <Directory>, <File>) -> Self`:
//!   builds one entry from the facts a directory read already returned.
//! - `MUST NOT` touch the filesystem: `Directory` and `File` are passed in,
//!   never re-queried with another `metadata` call.
//!
//! ## Limits
//!
//! - Does not inspect the entry: `Directory` and `File` are the caller's
//!   answer, so a symbolic link is neither.
//! - Does not validate that `Path`, `Relative` and `Name` describe the same
//!   entry.

use std::{
	ffi::OsString,
	path::{Path, PathBuf},
};

/// One directory entry the walk reached.
pub struct Struct {

	/// The absolute path of the entry.
	pub Path:PathBuf,

	/// The path relative to the walk's root.
	pub Relative:PathBuf,

	/// The entry's own name.
	pub Name:OsString,

	/// Whether the entry is a directory.
	pub Directory:bool,

	/// Whether the entry is a regular file.
	pub File:bool,
}

impl Struct {

	/// Build one entry from the facts a directory read already returned.
	pub fn Fn(
		Path:&Path,

		Relative:&Path,

		Name:&OsString,

		Directory:bool,

		File:bool,
	) -> Self {
		Self {
			Directory,

			File,

			Name:Name.clone(),

			Path:Path.to_path_buf(),

			Relative:Relative.to_path_buf(),
		}
	}
}
