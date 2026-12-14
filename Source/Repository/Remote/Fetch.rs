//! # Repository::Remote::Fetch: one fetch through the SSH agent
//!
//! ## What this is
//!
//! One fetch: the remote looked up, the refspecs and tag policy handed to
//! libgit2, and the SSH-agent callbacks attached.
//!
//! ## Why it exists
//!
//! `Save`, `Reset` and `Merge` fetched with different refspecs and tag
//! policies but the same options boilerplate. One call means the
//! credentials are attached in one place, and an empty refspec list means
//! the remote's default exactly as libgit2 defines it.
//!
//! ## What it refuses
//!
//! - A silent failure: the libgit2 cause is returned, not dropped.
//! - A password prompt: the callbacks come from `Credentials`, so the agent
//!   answers or the fetch fails.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Repository::Credentials;

/// Fetch the given refspecs from one remote.
pub fn Fn(
	Handle:&git2::Repository,

	Remote:&str,

	Refs:&[&str],

	Tags:git2::AutotagOption,
) -> Result<(), String> {
	let mut Found = Handle
		.find_remote(Remote)
		.map_err(|Cause| format!("remote {}: {}", Remote, Cause))?;

	let mut Options = git2::FetchOptions::new();

	Options.download_tags(Tags);

	Options.remote_callbacks(Credentials::Fn());

	Found
		.fetch(Refs, Some(&mut Options), None)
		.map_err(|Cause| format!("fetch {}: {}", Remote, Cause))
}
