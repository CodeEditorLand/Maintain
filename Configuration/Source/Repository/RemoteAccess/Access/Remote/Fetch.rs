//! # Repository::RemoteAccess::Access::Remote::Fetch: one fetch through the SSH agent
//!
//! ## Contract
//!
//! - `Fn(Handle: &git2::Repository, Remote: &str, Refs: &[&str], Tags:
//!   git2::AutotagOption) -> Result<(), String>`: fetch `Refs` from `Remote`
//!   with the crate credentials and tag policy, then record
//!   `refs/remotes/<Remote>/HEAD` if it does not resolve.
//! - `MUST` pass `Refs` unchanged to libgit2, so an empty list means the
//!   remote's default (mechanism: direct `fetch` call).
//! - Refuses a missing remote, fetch failure, or symbolic-ref write failure as
//!   `Err(String)` (mechanism: `Result` via `map_err` and `?`).
//!
//! ## Limits
//!
//! - Does not fall back to a password prompt; credentials come from
//!   `Credentials`.
//! - Does not update `refs/remotes/<Remote>/HEAD` when the advertisement names
//!   no `refs/heads/` branch or the link already resolves.

/// Fetch the given refspecs from one remote.
///
/// # Errors
///
/// Returns the libgit2 error text when the remote cannot be found, the fetch
/// fails, or the remote `HEAD` link cannot be written.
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
			crate::Repository::RemoteAccess::Access::Remote::Head::Fn(
				Handle, Remote,
			) {
			if let Some(Branch) = Target.strip_prefix("refs/heads/") {
				Handle
					.reference_symbolic(
						&Link,

						&format!("refs/remotes/{}/{}", Remote, Branch),

						true,

						"fetch: record remote HEAD",
					)
					.map_err(|Cause| format!("head {}: {}", Remote, Cause))?;
			}
		}
	}

	Ok(())
}

use crate::Repository::RemoteAccess::Auth::Credentials;
