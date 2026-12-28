//! # Test::Repository::Absorb::Support::Commit: Write one file, stage it, and commit it on `HEAD`.

/// Write one file, stage it, and commit it on `HEAD`.
pub(crate) fn Fn(
	At:&Path,

	Handle:&git2::Repository,

	File:&str,

	Body:&str,

	Message:&str,
) -> git2::Oid {

	fs::write(At.join(File), Body).expect("write");

	{
		let mut Index = Handle.index().expect("index");

		Index.add_path(Path::new(File)).expect("add");

		Index.write().expect("write index");
	}

	let Tree = Handle.index().expect("index").write_tree().expect("tree");

	let Object = Handle.find_tree(Tree).expect("find tree");

	let Signature = Handle.signature().expect("signature");

	let Parent = Handle.head().ok().and_then(|Each| Each.peel_to_commit().ok());

	let Parents:Vec<&git2::Commit> = Parent.iter().collect();

	Handle
		.commit(
			Some("HEAD"),

			&Signature,

			&Signature,

			Message,

			&Object,

			&Parents,
		)
		.expect("commit")
}

use std::{
	fs,
	path::{Path, PathBuf},
};
