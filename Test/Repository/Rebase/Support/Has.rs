//! # Test::Repository::Rebase::Support::Has: Whether the tree at `Commit` carries `File`.

/// Whether the tree at `Commit` carries `File`.
pub(crate) fn Fn(
	Handle:&git2::Repository,

	Commit:git2::Oid,

	File:&str,
) -> bool {

	Handle
		.find_commit(Commit)
		.expect("commit")
		.tree()
		.expect("tree")
		.get_path(Path::new(File))
		.is_ok()
}

use std::{
	fs,
	path::{Path, PathBuf},
};
