//! # Test::Repository::Rebase::Cases::fast_forwards_a_branch_with_nothing_to_replay: Assert an empty patch set moves `Integration` to `Current` instead of

/// Assert an empty patch set moves `Integration` to `Current` instead of
/// replaying.
#[test]
fn Fn() {

	let At = crate::Support::Scratch::Fn("rebase-forward");

	let Handle = crate::Support::Opened::Fn(&At);

	crate::Support::Commit::Fn(&At, &Handle, "A.txt", "a\n", "base");

	crate::Support::Branch::Fn(&Handle, "Integration");

	crate::Support::Branch::Fn(&Handle, "Current");

	crate::Support::Commit::Fn(&At, &Handle, "C.txt", "c\n", "mirror moved");

	LibraryMaintain::Repository::Upkeep::Mirror::Rebase::Fn(&At, true, false)
		.expect("rebase");

	assert_eq!(
		crate::Support::Tip::Fn(&Handle, "Integration"),

		crate::Support::Tip::Fn(&Handle, "Current"),

		"an empty patch set is moved, not replayed"
	);
}

use std::{
	fs,
	path::{Path, PathBuf},
};
