//! # Repository::RemoteAccess::Access::Remote::Push: one refspec pushed through the SSH agent
//!
//! ## Contract
//!
//! - `Fn(Handle: &git2::Repository, Remote: &str, RefSpec: &str) -> Result<(),
//!   String>`: push `RefSpec` to `Remote` with the crate credentials.
//! - Refuses a missing remote or push failure as `Err(String)` (mechanism:
//!   `Result` via `map_err` and `?`).
//!
//! ## Limits
//!
//! - Does not interpret or rewrite the refspec; a force push is a `+` supplied
//!   by the caller.
//! - Does not fall back to a password prompt; credentials come from
//!   `Credentials`.

use crate::Repository::RemoteAccess::Auth::Credentials;

/// Push one refspec to one remote.
///
/// # Errors
///
/// Returns the libgit2 error text when the remote cannot be found or the push
/// fails.
pub fn Fn(
	Handle:&git2::Repository,

	Remote:&str,

	RefSpec:&str,
) -> Result<(), String> {
	let mut Found = Handle
		.find_remote(Remote)
		.map_err(|Cause| format!("remote {}: {}", Remote, Cause))?;

	let mut Options = git2::PushOptions::new();

	Options.remote_callbacks(Credentials::Fn());

	Found
		.push(&[RefSpec], Some(&mut Options))
		.map_err(|Cause| format!("push {}: {}", Remote, Cause))
}
