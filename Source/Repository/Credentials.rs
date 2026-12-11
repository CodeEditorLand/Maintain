//! # Repository::Credentials: the SSH agent every remote call uses
//!
//! ## What this is
//!
//! One `RemoteCallbacks` builder: when the transport offers an SSH key, ask
//! the agent; otherwise fall back to libgit2's default credentials.
//!
//! ## Why it exists
//!
//! Every network call in this crate - fetch, push, the pin's `ls-remote` -
//! goes through libgit2, and libgit2's default callbacks carry no SSH key.
//! The first push over `ssh://` failed with `authentication required but no
//! callback set; class=Ssh (23); code=Auth (-16)`. One builder means every
//! call presents the agent's key, and a fetch cannot work where a push does
//! not.
//!
//! ## What it refuses
//!
//! - A password prompt: the agent answers, or the call fails; nothing here
//!   reads a terminal.
//! - A key file: the agent is the one holder of the key, so no path is
//!   named here.
//!
//! Implementation detail: `Fn` is the only function here.

/// The SSH-agent callbacks every remote call uses.
pub fn Fn() -> git2::RemoteCallbacks<'static> {
	let mut Callbacks = git2::RemoteCallbacks::new();

	Callbacks.credentials(|_Url, Username, Allowed| {
		if Allowed.contains(git2::CredentialType::SSH_KEY) {
			return git2::Cred::ssh_key_from_agent(Username.unwrap_or("git"));
		}

		git2::Cred::default()
	});

	Callbacks
}
