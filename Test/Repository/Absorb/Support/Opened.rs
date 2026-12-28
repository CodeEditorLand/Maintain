//! # Test::Repository::Absorb::Support::Opened: A repository with a committer identity and no upstream.

/// A repository with a committer identity and no upstream.
pub(crate) fn Fn(At:&Path) -> git2::Repository {

	let Handle = git2::Repository::init(At).expect("init");

	{
		let mut Config = Handle.config().expect("config");

		Config.set_str("user.name", "Test").expect("name");

		Config.set_str("user.email", "test@example.com").expect("email");
	}

	Handle
}

use std::{
	fs,
	path::{Path, PathBuf},
};
