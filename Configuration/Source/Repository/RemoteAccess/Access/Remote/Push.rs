//! # Repository::RemoteAccess::Access::Remote::Push: one refspec pushed through the SSH agent
//!
//! ## Contract
//!
//! - `Fn(Handle: &git2::Repository, Remote: &str, RefSpec: &str) -> Result<(),
//!   String>`: push `RefSpec` to `Remote` with the crate credentials.
//! - Falls back to `git push` through `Runtime::Command` when the libgit2 SSH
//!   transport fails (for example when libssh2 cannot select the host key type
//!   the remote advertises).
//! - Refuses a missing remote or push failure as `Err(String)` (mechanism:
//!   `Result` via `map_err` and `?`).
//!
//! ## Limits
//!
//! - Does not interpret or rewrite the refspec; a force push is a `+` supplied
//!   by the caller.
//! - Does not fall back to a password prompt; credentials come from
//!   `Credentials`, and the git fallback uses the host's SSH setup.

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

	match Found.push(&[RefSpec], Some(&mut Options)) {
		Ok(()) => Ok(()),

		Err(Cause) if Cause.class() == git2::ErrorClass::Ssh => {
			let Done = crate::Runtime::Command::Run::Fn(
				"git",

				&["push", Remote, RefSpec],

				Handle.workdir().unwrap_or_else(|| Handle.path()),
			)
			.map_err(|Each| Each.to_string())?;

			match Done.Code {
				0 => Ok(()),

				_ => {
					Err(format!(
						"push {}: {} (libgit2: {})",

						Remote,

						Done.Stderr.trim(),

						Cause
					))
				},
			}
		},

		Err(Cause) => Err(format!("push {}: {}", Remote, Cause)),
	}
}

use crate::Repository::RemoteAccess::Auth::Credentials;
