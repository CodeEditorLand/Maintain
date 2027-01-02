//! # Test::Repository::Rebase::Cases::fast_forwards_a_branch_with_nothing_to_replay: assert an empty patch set moves `Integration` to `Current` instead of replaying

/// Assert an empty patch set moves `Integration` to `Current` instead of
/// replaying.
#[test]
fn Fast_Forwards_A_Branch_With_Nothing_To_Replay() {
	let At = crate::Support::Scratch::Fn("rebase-forward");

	let Handle = crate::Support::Opened::Fn(&At);

	crate::Support::Commit::Fn(&At, &Handle, "A.txt", "a\n", "base");

	crate::Support::Branch::Fn(&Handle, "Integration");

	crate::Support::Branch::Fn(&Handle, "Current");

	crate::Support::Commit::Fn(&At, &Handle, "C.txt", "c\n", "mirror moved");

	::Repository::Upkeep::Mirror::Rebase::Fn(&At, true, false).expect("rebase");

	assert_eq!(
		crate::Support::Tip::Fn(&Handle, "Integration"),
		crate::Support::Tip::Fn(&Handle, "Current"),
		"an empty patch set is moved, not replayed"
	);
}
