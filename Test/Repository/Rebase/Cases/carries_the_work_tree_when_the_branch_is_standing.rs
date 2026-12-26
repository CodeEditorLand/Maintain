//! # Test::Repository::Rebase::Cases::carries_the_work_tree_when_the_branch_is_standing: Assert a checked-out `Integration` follows the moved branch in the work

/// Assert a checked-out `Integration` follows the moved branch in the work
/// tree.
#[test]
fn Fn() {

	let At = crate::Support::Scratch::Fn("rebase-standing");

	let Handle = crate::Support::Opened::Fn(&At);

	crate::Support::Commit::Fn(&At, &Handle, "A.txt", "a\n", "base");

	crate::Support::Branch::Fn(&Handle, "Integration");

	crate::Support::Branch::Fn(&Handle, "Current");

	crate::Support::Commit::Fn(&At, &Handle, "C.txt", "c\n", "mirror moved");

	crate::Support::Branch::Fn(&Handle, "Integration");

	LibraryMaintain::Repository::Upkeep::Mirror::Rebase::Fn(&At, true, false)
		.expect("rebase");

	assert_eq!(
		Handle.head().expect("head").shorthand().expect("name"),

		"Integration",

		"the branch the repository stands on is kept"
	);

	assert_eq!(
		crate::Support::Tip::Fn(&Handle, "Integration"),

		crate::Support::Tip::Fn(&Handle, "Current"),

		"the standing branch caught up"
	);

	assert!(
		At.join("C.txt").exists(),

		"the work tree followed the branch it stands on"
	);
}

use std::{
	fs,
	path::{Path, PathBuf},
};
