//! # Repository::RemoteAccess::Auth::Credentials: the SSH agent every remote call uses
//!
//! ## Contract
//!
//! - `Fn() -> git2::RemoteCallbacks<'static>`: builds callbacks whose
//!   credentials callback asks the SSH agent when `SSH_KEY` is allowed, and
//!   otherwise falls back to `git2::Cred::default()`.
//! - `MUST` never read a terminal or name a key file (mechanism: only
//!   `Cred::ssh_key_from_agent` and `Cred::default`).
//!
//! ## Limits
//!
//! - Does not prompt for a password; authentication fails if the agent cannot
//!   answer.
//! - Does not choose a username beyond the offered one, defaulting to `"git"`.
//!
//! Because: libgit2's default callbacks carry no SSH key, so every network call
//! needs the agent's key presented.

/// The SSH-agent callbacks every remote call uses.
pub fn Fn() -> git2::RemoteCallbacks<'static> {

	let mut Callbacks = git2::RemoteCallbacks::new();

	Callbacks.credentials(|_URL, Username, Allowed| {
		if Allowed.contains(git2::CredentialType::SSH_KEY) {
			return git2::Cred::ssh_key_from_agent(Username.unwrap_or("git"));
		}

		git2::Cred::default()
	});

	Callbacks
}
