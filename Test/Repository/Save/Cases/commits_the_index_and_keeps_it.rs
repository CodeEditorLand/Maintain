//! # Test::Repository::Save::Cases::commits_the_index_and_keeps_it: Assert `Save` commits the staged blob bytes and leaves the author's index

/// Assert `Save` commits the staged blob bytes and leaves the author's index
/// intact.
#[test]
fn Fn() {

	let At = crate::Support::Scratch::Fn("save");

	let Handle = crate::Support::Opened::Fn(&At);

	fs::write(At.join("Staged.txt"), "staged\n").expect("write");

	fs::write(At.join("Both.txt"), "staged\n").expect("write");

	{
		let mut Index = Handle.index().expect("index");

		Index.add_path(Path::new("Staged.txt")).expect("add");

		Index.add_path(Path::new("Both.txt")).expect("add");

		Index.write().expect("write index");
	}

	// The work tree now disagrees with the index: only the staged bytes count.
	fs::write(At.join("Both.txt"), "unstaged edit\n").expect("write");

	LibraryMaintain::Repository::Upkeep::Commit::Save::Fn(&At, true, false)
		.expect("save");

	assert_eq!(
		Handle
			.head()
			.expect("head")
			.peel_to_commit()
			.expect("commit")
			.tree()
			.expect("tree")
			.get_path(Path::new("Both.txt"))
			.expect("path")
			.to_object(&Handle)
			.expect("object")
			.as_blob()
			.expect("blob")
			.content(),

		b"staged\n",

		"the commit must carry the staged bytes, not the work tree"
	);

	// The author's index survives: it still holds two entries.
	let Index = Handle.index().expect("index");

	assert_eq!(Index.len(), 2, "the real index must not be replaced");

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::{Path, PathBuf},
};
