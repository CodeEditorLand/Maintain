//! # Runtime::Shell::Resolve::Directory: the directory of the resolved shell

/// The directory of the resolved shell when it is an absolute path.
pub fn Fn() -> Option<PathBuf> {

	super::Found::Fn().and_then(|Path| Path.parent().map(Std_Path::to_path_buf))
}

use std::path::{Path as Std_Path, PathBuf};
