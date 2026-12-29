//! # Repository::Gitlink::Declare::Submodules::Load::Read: Open the declaration file a repository commits, when it has one.

/// Open the declaration file a repository commits, when it has one.
pub(crate) fn Fn(At:&Path) -> Option<git2::Config> {
	let File = At.join(".gitmodules");

	if !File.is_file() {
		return None;
	}

	git2::Config::open(&File).ok()
}

use std::path::{Path, PathBuf};

use ::Generator::Runtime::Error::{Enum, Result::Type};
