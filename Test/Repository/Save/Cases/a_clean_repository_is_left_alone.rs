//! # Test::Repository::Save::Cases::a_clean_repository_is_left_alone: Assert a repository with nothing staged gets no new commit.

/// Assert a repository with nothing staged gets no new commit.
#[test]
fn Fn() {

	let At = crate::Support::Scratch::Fn("save-clean");

	let Handle = crate::Support::Opened::Fn(&At);

	{
		let Signature = Handle
			.signature()
			.or_else(|_| git2::Signature::now("Test", "test@example.com"))
			.expect("signature");

		let Tree = {
			let mut Index = Handle.index().expect("index");

			Index.write_tree().expect("tree")
		};

		let Object = Handle.find_tree(Tree).expect("find");

		Handle
			.commit(Some("HEAD"), &Signature, &Signature, "first", &Object, &[])
			.expect("commit");
	}

	LibraryMaintain::Repository::Upkeep::Commit::Save::Fn(&At, true, false)
		.expect("save");

	assert_eq!(
		Handle
			.head()
			.expect("head")
			.peel_to_commit()
			.expect("commit")
			.parent_count(),

		0,

		"nothing staged means no commit"
	);

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::{Path, PathBuf},
};
