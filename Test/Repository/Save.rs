//! # Maintain::Test::Repository::Save: the staged bytes are what gets committed
//!
//! ## What this is
//!
//! A scratch repository, two staged files, a work tree that diverges from the
//! index, and the assertion that `Save` commits the **index** and leaves the
//! author's index intact.
//!
//! ## What it refuses
//!
//! - A commit that takes work-tree bytes instead of staged bytes, or that
//!   disturbs the index: the assertion fails the test.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	fs,
	path::{Path, PathBuf},
};

/// A fresh scratch directory for one test.
fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"maintain-{}-{}",
		Name,
		std::process::id()
	));

	let _ = fs::remove_dir_all(&At);

	fs::create_dir_all(&At).expect("scratch");

	At
}

/// A repository with a committer identity and no upstream.
fn Opened(At:&Path) -> git2::Repository {
	let Handle = git2::Repository::init(At).expect("init");

	{
		let mut Config = Handle.config().expect("config");

		Config.set_str("user.name", "Test").expect("name");

		Config.set_str("user.email", "test@example.com").expect("email");
	}

	Handle
}

#[test]
fn commits_the_index_and_keeps_it() {
	let At = Scratch("save");

	let Handle = Opened(&At);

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

	Maintain::Repository::Save::Fn(&At, true, false).expect("save");

	let Head = Handle.head().expect("head").peel_to_commit().expect("commit");

	let Tree = Head.tree().expect("tree");

	let Entry = Tree.get_path(Path::new("Both.txt")).expect("path");

	let Blob = Entry.to_object(&Handle).expect("object");

	assert_eq!(
		Blob.as_blob().expect("blob").content(),
		b"staged\n",
		"the commit must carry the staged bytes, not the work tree"
	);

	// The author's index survives: still two entries, still staged content.
	let Index = Handle.index().expect("index");

	assert_eq!(Index.len(), 2, "the real index must not be replaced");

	let _ = fs::remove_dir_all(&At);
}

#[test]
fn a_clean_repository_is_left_alone() {
	let At = Scratch("save-clean");

	let Handle = Opened(&At);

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

	Maintain::Repository::Save::Fn(&At, true, false).expect("save");

	let Count = Handle
		.head()
		.expect("head")
		.peel_to_commit()
		.expect("commit")
		.parent_count();

	assert_eq!(Count, 0, "nothing staged means no commit");

	let _ = fs::remove_dir_all(&At);
}
