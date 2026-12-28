//! # Test::Repository::Rebase::Cases::replays_the_patch_onto_the_moved_mirror: Assert the patch is replayed as a new commit onto the moved mirror without

/// Assert the patch is replayed as a new commit onto the moved mirror without
/// switching the repository.
#[test]
fn Fn() {

	let At = crate::Support::Scratch::Fn("rebase-replay");

	let Handle = crate::Support::Opened::Fn(&At);

	crate::Support::Commit::Fn(&At, &Handle, "A.txt", "a\n", "base");

	crate::Support::Branch::Fn(&Handle, "Integration");

	let Patch =
		crate::Support::Commit::Fn(&At, &Handle, "B.txt", "b\n", "patch");

	crate::Support::Branch::Fn(&Handle, "Current");

	let Mirror = crate::Support::Commit::Fn(
		&At,

		&Handle,

		"C.txt",

		"c\n",

		"mirror moved",
	);

	let Before = crate::Support::Tip::Fn(&Handle, "Current");

	LibraryMaintain::Repository::Upkeep::Mirror::Rebase::Fn(&At, true, false)
		.expect("rebase");

	let After = crate::Support::Tip::Fn(&Handle, "Integration");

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

	assert!(crate::Support::Has::Fn(&Handle, After, "A.txt"), "base file kept");

	assert!(
		crate::Support::Has::Fn(&Handle, After, "B.txt"),

		"patch file kept"
	);

	assert!(
		crate::Support::Has::Fn(&Handle, After, "C.txt"),

		"mirror file arrived"
	);

	assert_eq!(
		crate::Support::Tip::Fn(&Handle, "Current"),

		Before,

		"Current is never written"
	);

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

use std::{
	fs,
	path::{Path, PathBuf},
};
