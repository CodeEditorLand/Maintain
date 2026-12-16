//! # Walk::Entry: one directory entry the walk reached
//!
//! ## What this is
//!
//! The four facts the walk's fence and visitor ask about: the absolute path,
//! the path below the root, the file name and whether the entry is a
//! directory or a regular file.
//!
//! ## Why it exists
//!
//! The two callbacks are the whole policy of a walk. Giving them one value
//! with the facts they need means a fence can refuse a directory by name and
//! a visitor can keep a file by extension without either touching the
//! filesystem again.
//!
//! ## What it refuses
//!
//! - A followed link: the entry is built from `file_type`, so a symbolic link
//!   is neither a directory to enter nor a file to keep.
//! - A second stat: the type comes from the directory read that produced the
//!   entry, never from another `metadata` call.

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
			Path:Path.to_path_buf(),

			Relative:Relative.to_path_buf(),

			Name:Name.clone(),

			Directory,

			File,
		}
	}
}
