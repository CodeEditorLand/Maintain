//! # Repository::Remote::Fetch: one fetch through the SSH agent
//!
//! ## What this is
//!
//! One fetch: the remote looked up, the refspecs and tag policy handed to
//! libgit2, the SSH-agent callbacks attached, and the remote's default
//! branch recorded as `refs/remotes/<remote>/HEAD` when it has none.
//!
//! ## Why it exists
//!
//! `Save`, `Reset` and `Merge` fetched with different refspecs and tag
//! policies but the same options boilerplate. One call means the
//! credentials are attached in one place, and an empty refspec list means
//! the remote's default exactly as libgit2 defines it. libgit2 does not
//! write the remote-tracking `HEAD` symbolic ref on fetch, so a repository
//! fetched for the first time has no `Parent/HEAD` for `Reset` to read; the
//! branch is asked of the live advertisement through `Remote::Head` once,
//! and later fetches find the link already present.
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
		.map_err(|Cause| format!("fetch {}: {}", Remote, Cause))?;

	let Link = format!("refs/remotes/{}/HEAD", Remote);

	let Live = Handle
		.find_reference(&Link)
		.ok()
		.and_then(|Each| Each.resolve().ok())
		.is_some();

	if !Live {
		if let Some(Target) =
			crate::Repository::Remote::Head::Fn(Handle, Remote)
		{
			if let Some(Branch) = Target.strip_prefix("refs/heads/") {
				let Tracking = format!("refs/remotes/{}/{}", Remote, Branch);

				Handle
					.reference_symbolic(
						&Link,
						&Tracking,
						true,
						"fetch: record remote HEAD",
					)
					.map_err(|Cause| format!("head {}: {}", Remote, Cause))?;
			}
		}
	}

	Ok(())
}
