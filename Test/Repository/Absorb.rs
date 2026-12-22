//! # LibraryMaintain::Test::Repository::Absorb: the embedded store moves and the pointer follows
//!
//! ## Contract
//!
//! - `LibraryMaintain::Repository::Absorb::Fn(<At>, false) -> Result<String,
//!   Error>`: over a parent with one initialised submodule whose `.git` is a
//!   real directory, reports `absorbed 1`, moves the store to
//!   `.git/modules/Sub`, leaves a `gitdir:` pointer in `Sub/.git` and writes
//!   `core.worktree`, so the reopened store resolves to the moved store with
//!   `Sub` as its work tree.
//! - `MUST` report `absorbed 0` and `1 already` on a second run once `.git` is
//!   a pointer file (mechanism: the report assertions).
//! - Refuses a wrong relative pointer or a missing `core.worktree`: the
//!   reopened-store and work-tree assertions fail (mechanism: `assert_eq!`).
//!
//! ## Limits
//!
//! - Proves one submodule in one scratch repository; it does not test the
//!   existing-store refusal, a dry run, or more than one submodule.
//! - Scratch directories live under the system temporary directory and are
//!   removed at the end of the test.
//!
//! Test harness: `Scratch`, `Opened` and `Commit` build the scratch parent
//! and submodule for `moves_the_store_and_leaves_a_working_pointer`.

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

/// Write one file, stage it, and commit it on `HEAD`.
fn Commit(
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

/// Assert one absorb moves the store, writes a working pointer and is a
/// no-op the second time.
#[test]
fn moves_the_store_and_leaves_a_working_pointer() {
	let At = Scratch("absorb");

	let Handle = Opened(&At);

	// The submodule: a real repository, with its own `.git` directory, which is
	// exactly the layout the verb exists to repair.
	let Sub = At.join("Sub");

	fs::create_dir_all(&Sub).expect("sub");

	let Inner = Opened(&Sub);

	Commit(&Sub, &Inner, "S.txt", "s\n", "sub base");

	let Head =
		Inner.head().expect("head").peel_to_commit().expect("commit").id();

	fs::write(
		At.join(".gitmodules"),
		"[submodule \"Sub\"]\n\tpath = Sub\n\turl = ./Sub\n",
	)
	.expect("gitmodules");

	{
		let mut Index = Handle.index().expect("index");

		Index.add_path(Path::new(".gitmodules")).expect("add modules");

		Index
			.add(&git2::IndexEntry {
				ctime:git2::IndexTime::new(0, 0),

				dev:0,

				file_size:0,

				flags:0,

				flags_extended:0,

				gid:0,

				id:Head,

				ino:0,

				mode:0o160000,

				mtime:git2::IndexTime::new(0, 0),

				path:b"Sub".to_vec(),

				uid:0,
			})
			.expect("add gitlink");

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
			"submodule",
			&Object,
			&Parents,
		)
		.expect("commit");

	let Target = LibraryMaintain::Repository::Open::Fn(&At).expect("open");

	let Report = LibraryMaintain::Repository::Absorb::Fn(&Target, false)
		.expect("absorb");

	assert!(Report.contains("absorbed 1"), "{}", Report);

	assert!(At.join("Sub/.git").is_file(), "the submodule now points");

	assert!(At.join(".git/modules/Sub").is_dir(), "the store moved");

	let Reopened = git2::Repository::open(Sub.clone()).expect("reopen");

	assert_eq!(
		Reopened.path().canonicalize().expect("canonical store"),
		At.join(".git/modules/Sub").canonicalize().expect("canonical store"),
		"the pointer resolves to the moved store"
	);

	assert_eq!(
		Reopened
			.workdir()
			.map(|Each| Each.canonicalize().expect("canonical work tree")),
		Some(Sub.canonicalize().expect("canonical work tree")),
		"the moved store knows its work tree"
	);

	let Again = LibraryMaintain::Repository::Absorb::Fn(&Target, false)
		.expect("absorb again");

	assert!(Again.contains("absorbed 0"), "{}", Again);

	assert!(Again.contains("1 already"), "{}", Again);

	let _ = fs::remove_dir_all(&At);
}
