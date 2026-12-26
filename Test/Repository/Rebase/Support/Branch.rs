//! # Test::Repository::Rebase::Support::Branch: Put the repository on `Name`, creating it at `HEAD` when it is absent.

/// Put the repository on `Name`, creating it at `HEAD` when it is absent.
pub(crate) fn Fn(Handle:&git2::Repository, Name:&str) {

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

use std::{
	fs,
	path::{Path, PathBuf},
};
