//! # LibraryMaintain::Test::Repository::Rebase: the patch is replayed, the work tree is not switched
//!
//! ## Contract
//!
//! - `LibraryMaintain::Repository::Rebase::Fn(&At, true, false) -> Result<(),
//!   Error>`: over a scratch repository with `Current` ahead and one patch on
//!   `Integration`, replays the patch onto `Current` as a new commit, keeps
//!   `A.txt`, `B.txt` and `C.txt`, leaves `Current` and `HEAD` unchanged and
//!   does not check the work tree out onto the patch.
//! - `MUST` fast-forward `Integration` to `Current` when it has no own commits
//!   (mechanism: `Tip` equality assertion).
//! - `MUST` keep `Integration` checked out and move its work tree along when
//!   the repository stands on it (mechanism: `HEAD` shorthand and file
//!   assertions).
//! - `MUST NOT` move `Integration` or leave rebase state on a conflicting
//!   replay (mechanism: `Tip` equality and `RepositoryState::Clean`
//!   assertions).
//!
//! ## Limits
//!
//! - Proves the branch and work-tree outcomes on one scratch repository per
//!   case; it does not test multiple repositories, dry-run output or a dirty
//!   work tree refusal.
//!
//! Test harness: `Scratch`, `Opened`, `Commit`, `Branch`, `Tip` and `Has`
//! build and read the scratch repositories for the four test cases.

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

/// Put the repository on `Name`, creating it at `HEAD` when it is absent.
fn Branch(Handle:&git2::Repository, Name:&str) {
	// The branch a fresh repository starts on is whatever `init.defaultBranch`
	// names, and this workspace names it `Current`, so a branch that is already
	// there is checked out rather than created.
	if Handle.find_branch(Name, git2::BranchType::Local).is_err() {
		let Head =
			Handle.head().and_then(|Each| Each.peel_to_commit()).expect("head");

		Handle.branch(Name, &Head, false).expect("branch");
	}

	Handle.set_head(&format!("refs/heads/{}", Name)).expect("set head");

	let mut Options = git2::build::CheckoutBuilder::new();

	Options.force();

	Handle.checkout_head(Some(&mut Options)).expect("checkout");
}

/// The commit one local branch names.
fn Tip(Handle:&git2::Repository, Name:&str) -> git2::Oid {
	Handle
		.find_branch(Name, git2::BranchType::Local)
		.expect("branch")
		.get()
		.peel_to_commit()
		.expect("commit")
		.id()
}

/// Whether the tree at `Commit` carries `File`.
fn Has(Handle:&git2::Repository, Commit:git2::Oid, File:&str) -> bool {
	Handle
		.find_commit(Commit)
		.expect("commit")
		.tree()
		.expect("tree")
		.get_path(Path::new(File))
		.is_ok()
}

/// Assert the patch is replayed as a new commit onto the moved mirror without
/// switching the repository.
#[test]
fn replays_the_patch_onto_the_moved_mirror() {
	let At = Scratch("rebase-replay");

	let Handle = Opened(&At);

	Commit(&At, &Handle, "A.txt", "a\n", "base");

	Branch(&Handle, "Integration");

	let Patch = Commit(&At, &Handle, "B.txt", "b\n", "patch");

	Branch(&Handle, "Current");

	let Mirror = Commit(&At, &Handle, "C.txt", "c\n", "mirror moved");

	let Before = Tip(&Handle, "Current");

	LibraryMaintain::Repository::Rebase::Fn(&At, true, false).expect("rebase");

	let After = Tip(&Handle, "Integration");

	assert_ne!(After, Patch, "the patch commit was replayed, not reused");

	assert_eq!(
		Handle
			.find_commit(After)
			.expect("commit")
			.parent_id(0)
			.expect("parent"),
		Mirror,
		"the replayed patch sits on the moved mirror"
	);

	assert!(Has(&Handle, After, "A.txt"), "base file kept");

	assert!(Has(&Handle, After, "B.txt"), "patch file kept");

	assert!(Has(&Handle, After, "C.txt"), "mirror file arrived");

	assert_eq!(Tip(&Handle, "Current"), Before, "Current is never written");

	assert_eq!(
		Handle.head().expect("head").shorthand().expect("name"),
		"Current",
		"the repository was not switched"
	);

	assert!(
		!At.join("B.txt").exists(),
		"the work tree was not checked out onto the patch"
	);
}

/// Assert an empty patch set moves `Integration` to `Current` instead of
/// replaying.
#[test]
fn fast_forwards_a_branch_with_nothing_to_replay() {
	let At = Scratch("rebase-forward");

	let Handle = Opened(&At);

	Commit(&At, &Handle, "A.txt", "a\n", "base");

	Branch(&Handle, "Integration");

	Branch(&Handle, "Current");

	Commit(&At, &Handle, "C.txt", "c\n", "mirror moved");

	LibraryMaintain::Repository::Rebase::Fn(&At, true, false).expect("rebase");

	assert_eq!(
		Tip(&Handle, "Integration"),
		Tip(&Handle, "Current"),
		"an empty patch set is moved, not replayed"
	);
}

/// Assert a checked-out `Integration` follows the moved branch in the work
/// tree.
#[test]
fn carries_the_work_tree_when_the_branch_is_standing() {
	let At = Scratch("rebase-standing");

	let Handle = Opened(&At);

	Commit(&At, &Handle, "A.txt", "a\n", "base");

	Branch(&Handle, "Integration");

	Branch(&Handle, "Current");

	Commit(&At, &Handle, "C.txt", "c\n", "mirror moved");

	Branch(&Handle, "Integration");

	LibraryMaintain::Repository::Rebase::Fn(&At, true, false).expect("rebase");

	assert_eq!(
		Handle.head().expect("head").shorthand().expect("name"),
		"Integration",
		"the branch the repository stands on is kept"
	);

	assert_eq!(
		Tip(&Handle, "Integration"),
		Tip(&Handle, "Current"),
		"the standing branch caught up"
	);

	assert!(
		At.join("C.txt").exists(),
		"the work tree followed the branch it stands on"
	);
}

/// Assert a conflicting replay leaves `Integration` at its old tip and the
/// repository clean.
#[test]
fn leaves_the_branch_alone_when_the_replay_conflicts() {
	let At = Scratch("rebase-conflict");

	let Handle = Opened(&At);

	Commit(&At, &Handle, "A.txt", "a\n", "base");

	Branch(&Handle, "Integration");

	Commit(&At, &Handle, "A.txt", "ours\n", "our patch");

	let Patch = Tip(&Handle, "Integration");

	Branch(&Handle, "Current");

	Commit(&At, &Handle, "A.txt", "theirs\n", "their change");

	LibraryMaintain::Repository::Rebase::Fn(&At, true, false).expect("rebase");

	assert_eq!(
		Tip(&Handle, "Integration"),
		Patch,
		"a conflict writes nothing and leaves the branch where it was"
	);

	assert!(
		matches!(Handle.state(), git2::RepositoryState::Clean),
		"no rebase state is left behind"
	);

	let _ = fs::remove_dir_all(&At);
}
