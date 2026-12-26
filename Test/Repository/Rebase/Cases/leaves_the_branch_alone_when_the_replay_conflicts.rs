//! # Test::Repository::Rebase::Cases::leaves_the_branch_alone_when_the_replay_conflicts: Assert a conflicting replay leaves `Integration` at its old tip and the

/// Assert a conflicting replay leaves `Integration` at its old tip and the
/// repository clean.
#[test]
fn Fn() {

	let At = crate::Support::Scratch::Fn("rebase-conflict");

	let Handle = crate::Support::Opened::Fn(&At);

	crate::Support::Commit::Fn(&At, &Handle, "A.txt", "a\n", "base");

	crate::Support::Branch::Fn(&Handle, "Integration");

	crate::Support::Commit::Fn(&At, &Handle, "A.txt", "ours\n", "our patch");

	let Patch = crate::Support::Tip::Fn(&Handle, "Integration");

	crate::Support::Branch::Fn(&Handle, "Current");

	crate::Support::Commit::Fn(
		&At,

		&Handle,

		"A.txt",

		"theirs\n",

		"their change",
	);

	LibraryMaintain::Repository::Upkeep::Mirror::Rebase::Fn(&At, true, false)
		.expect("rebase");

	assert_eq!(
		crate::Support::Tip::Fn(&Handle, "Integration"),

		Patch,

		"a conflict writes nothing and leaves the branch where it was"
	);

	assert!(
		matches!(Handle.state(), git2::RepositoryState::Clean),

		"no rebase state is left behind"
	);

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::{Path, PathBuf},
};
