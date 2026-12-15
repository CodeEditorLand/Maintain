//! # REPL::CommitREPL: only the projection bytes it names are committed
//!
//! ## What this is
//!
//! A scratch repository with two files, one named projection changed and one
//! unrelated file edited and staged, and the assertions that `CommitREPL`
//! commits only the named file under `Store <Store@Editor.Land>`, leaves the
//! other edit alone, makes no empty commit, and produces the same commit id
//! for the same parent, tree and message.
//!
//! ## Why it exists
//!
//! CommitREPL is a development-only observer that replaces `git add . ; git
//! commit` for projection output; the properties that matter are exactly the
//! ones `git add .` breaks.

#![allow(non_snake_case)]

use std::{
	fs,
	path::{Path, PathBuf},
};

/// A fresh scratch directory for one test.
fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"maintain-commitrepl-{}-{}",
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

/// Seed the base commit with a fixed identity and time, so two scratch
/// repositories seeded alike share the same base commit id.
fn Seed(Handle:&git2::Repository, At:&Path, Files:&[(&str, &str)]) {
	for (Name, Body) in Files {
		let Full = At.join(Name);

		if let Some(Parent) = Full.parent() {
			fs::create_dir_all(Parent).expect("mkdir");
		}

		fs::write(Full, Body).expect("write");
	}

	let mut Index = Handle.index().expect("index");

	for (Name, _) in Files {
		Index.add_path(Path::new(Name)).expect("add");
	}

	Index.write().expect("index write");

	let Tree = Index.write_tree().expect("tree");

	let Tree = Handle.find_tree(Tree).expect("find tree");

	let Time = git2::Time::new(0, 0);

	let Signature = git2::Signature::new("Test", "test@example.com", &Time)
		.expect("signature");

	Handle
		.commit(Some("HEAD"), &Signature, &Signature, "base", &Tree, &[])
		.expect("commit");
}

#[test]
fn commits_only_the_named_projection_with_the_store_identity() {
	let At = Scratch("only");

	let Handle = Opened(&At);

	Seed(
		&Handle,
		&At,
		&[("Model/Changes.md", "old\n"), ("Other.txt", "other\n")],
	);

	fs::write(At.join("Model/Changes.md"), "new\n").expect("write");

	fs::write(At.join("Other.txt"), "edited\n").expect("write");

	// Stage the unrelated edit too: it still must not enter the commit.
	{
		let mut Index = Handle.index().expect("index");

		Index.add_path(Path::new("Other.txt")).expect("add");

		Index.write().expect("index write");
	}

	let Target = Maintain::Repository::Open::Fn(&At).expect("open");

	let Oid = Maintain::REPL::CommitREPL::Commit(
		&Target,
		&[At.join("Model/Changes.md")],
		"project(Store): 1 file(s)",
	)
	.expect("commit")
	.expect("a commit was made");

	let Head = Handle.head().expect("head").peel_to_commit().expect("commit");

	assert_eq!(Head.id(), Oid);

	assert_eq!(Head.message().expect("message"), "project(Store): 1 file(s)");

	assert_eq!(Head.author().name().expect("author name"), "Store");

	assert_eq!(
		Head.author().email().expect("author email"),
		"Store@Editor.Land"
	);

	assert_eq!(Head.committer().name().expect("committer name"), "Store");

	assert_eq!(
		Head.committer().email().expect("committer email"),
		"Store@Editor.Land"
	);

	let Tree = Head.tree().expect("tree");

	let Changed = Tree
		.get_path(Path::new("Model/Changes.md"))
		.expect("path")
		.to_object(&Handle)
		.expect("object");

	assert_eq!(Changed.as_blob().expect("blob").content(), b"new\n");

	let Other = Tree
		.get_path(Path::new("Other.txt"))
		.expect("path")
		.to_object(&Handle)
		.expect("object");

	assert_eq!(
		Other.as_blob().expect("blob").content(),
		b"other\n",
		"the unrelated edit must not enter the commit"
	);

	// The same tree again produces no empty commit.
	let Again = Maintain::REPL::CommitREPL::Commit(
		&Target,
		&[At.join("Model/Changes.md")],
		"project(Store): 1 file(s)",
	)
	.expect("commit");

	assert!(Again.is_none(), "unchanged projection must not commit");

	let _ = fs::remove_dir_all(&At);
}

#[test]
fn same_parent_tree_and_message_is_the_same_static_commit() {
	let First = Scratch("static-a");

	let Second = Scratch("static-b");

	let A = Opened(&First);

	let B = Opened(&Second);

	Seed(&A, &First, &[("Model/Changes.md", "old\n")]);

	Seed(&B, &Second, &[("Model/Changes.md", "old\n")]);

	fs::write(First.join("Model/Changes.md"), "new\n").expect("write");

	fs::write(Second.join("Model/Changes.md"), "new\n").expect("write");

	let Target_A = Maintain::Repository::Open::Fn(&First).expect("open");

	let Target_B = Maintain::Repository::Open::Fn(&Second).expect("open");

	let Oid_A = Maintain::REPL::CommitREPL::Commit(
		&Target_A,
		&[First.join("Model/Changes.md")],
		"project(Store): 1 file(s)",
	)
	.expect("commit")
	.expect("commit");

	let Oid_B = Maintain::REPL::CommitREPL::Commit(
		&Target_B,
		&[Second.join("Model/Changes.md")],
		"project(Store): 1 file(s)",
	)
	.expect("commit")
	.expect("commit");

	assert_eq!(
		Oid_A, Oid_B,
		"the static commit is a pure function of its inputs"
	);

	let _ = fs::remove_dir_all(&First);

	let _ = fs::remove_dir_all(&Second);
}

#[test]
fn condense_regenerates_records_and_commits_only_changed_projections() {
	let At = Scratch("condense");

	let Handle = Opened(&At);

	Seed(
		&Handle,
		&At,
		&[
			("Policy.json", "{}\n"),
			("Element/X/Model/Features.md", "old\n"),
		],
	);

	let Store = At.join("Target").join("Knowledge.redb");

	fs::create_dir_all(At.join("Target")).expect("target dir");

	Store::Change::Write(&Store, &[]).expect("store");

	// The root is resolved from MAINTAIN_ROOT; this is the only test in this
	// binary that sets it.
	unsafe {
		std::env::set_var("MAINTAIN_ROOT", &At);
	}

	let Outcome = Maintain::REPL::Condense::Fn(
		&Store,
		"X",
		"condense test predicate",
	);

	unsafe {
		std::env::remove_var("MAINTAIN_ROOT");
	}

	Outcome.expect("condense");

	let Head = Handle.head().expect("head").peel_to_commit().expect("commit");

	assert_eq!(
		Head.message().expect("message"),
		"condense(X): 1 file(s)"
	);

	assert_eq!(Head.author().name().expect("author name"), "Store");

	assert_eq!(
		Head.author().email().expect("author email"),
		"Store@Editor.Land"
	);

	let Tree = Head.tree().expect("tree");

	let Features = Tree
		.get_path(Path::new("Element/X/Model/Features.md"))
		.expect("path")
		.to_object(&Handle)
		.expect("object");

	let Rendered = Features.as_blob().expect("blob").content();

	assert_ne!(Rendered, b"old\n", "the projection must be regenerated");

	let Rows = Store::Change::Read(&Store).expect("changes");

	assert_eq!(Rows.len(), 1, "one row for the one changed projection");

	assert_eq!(Rows[0].Path, "Element/X/Model/Features.md");

	assert_eq!(Rows[0].Predicate, "condense test predicate");

	assert_eq!(Rows[0].Verdict, "landed");

	assert_eq!(Rows[0].Gate, "Store::Model::Gate");

	let Before_Oid = Head.id();

	// A second condense with the same store renders the same bytes: no row,
	// no commit.
	unsafe {
		std::env::set_var("MAINTAIN_ROOT", &At);
	}

	let Again = Maintain::REPL::Condense::Fn(
		&Store,
		"X",
		"condense test predicate",
	);

	unsafe {
		std::env::remove_var("MAINTAIN_ROOT");
	}

	Again.expect("condense again");

	let Head = Handle.head().expect("head").peel_to_commit().expect("commit");

	assert_eq!(Head.id(), Before_Oid, "unchanged projection must not commit");

	assert_eq!(
		Store::Change::Read(&Store).expect("changes").len(),
		1,
		"unchanged projection must not add a row"
	);

	let _ = fs::remove_dir_all(&At);
}
