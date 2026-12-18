//! # Repository::Remote::Head: the branch a remote's HEAD names
//!
//! ## What this is
//!
//! One `connect_auth` probe that reads the remote's advertised default branch
//! and returns it as a ref name (`refs/heads/dev`).
//!
//! ## Why it exists
//!
//! libgit2's fetch disconnects before it returns, so the advertisement that
//! carried the default branch is gone by the time a caller can ask for it,
//! and `git_remote_default_branch` refuses a disconnected remote. `Reset`
//! reads `refs/remotes/Parent/HEAD` after the fetch; a repository that has
//! never been fetched from its `Parent` has no such ref and the reset was
//! reported as unresolved even though the branch had just arrived. Asking
//! while connected is the one way to learn the name without a second fetch.
//!
//! ## What it refuses
//!
//! - A guess from local branch names: the remote's own advertisement is the
//!   answer, or the probe returns `None`.
//! - A password prompt: the probe carries the agent callbacks, like every other
//!   remote call.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Repository::Credentials;

/// The ref name the remote's HEAD points at, or `None` when it advertises none.
pub fn Fn(Handle:&git2::Repository, Remote:&str) -> Option<String> {
	let mut Found = Handle.find_remote(Remote).ok()?;

	let Connection = Found
		.connect_auth(git2::Direction::Fetch, Some(Credentials::Fn()), None)
		.ok()?;

	let Target = Connection.default_branch().ok()?;

	Target.as_str().ok().map(str::to_string)
}
