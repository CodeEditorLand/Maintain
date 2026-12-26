//! # Walk::Entry::Fn: build one entry from the facts a directory read already returned

impl super::Struct {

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

use std::{
	ffi::OsString,
	path::{Path, PathBuf},
};
