//! # Repository::Absorb: the embedded store moves and the pointer follows
//!
//! ## What this is
//!
//! A parent repository with one submodule checked out as a full repository - a
//! real `.git` directory - and the assertion that `Absorb` moves that
//! directory into `.git/modules`, leaves a `gitdir:` pointer in its place, and
//! writes the `core.worktree` the moved store needs.
//!
//! ## Why it exists
//!
//! The verb used to be a `git submodule absorbgitdirs` process call, and the
//! claim that replaces it is that the operation is a directory move, one line
//! of pointer text and one configuration key. A pointer with a wrong relative
//! path, or a store whose `core.worktree` is missing, still looks absorbed on
//! disk and only fails later - when something tries to open the submodule. So
//! the store is reopened here and its work tree asserted.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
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

				mtime:git2::IndexTime::new(0, 0),

				dev:0,

				ino:0,

				mode:0o160000,

				uid:0,

				gid:0,

				file_size:0,

				id:Head,

				flags:0,

				flags_extended:0,

				path:b"Sub".to_vec(),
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

	let Target = Maintain::Repository::Open::Fn(&At).expect("open");

	let Report =
		Maintain::Repository::Absorb::Fn(&Target, false).expect("absorb");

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

	let Again =
		Maintain::Repository::Absorb::Fn(&Target, false).expect("absorb again");

	assert!(Again.contains("absorbed 0"), "{}", Again);

	assert!(Again.contains("1 already"), "{}", Again);

	let _ = fs::remove_dir_all(&At);
}
