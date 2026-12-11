//! # Repository::Pin::Served: whether a remote can serve one commit
//!
//! ## What this is
//!
//! The question `Pin` asks before it records a gitlink: does the submodule's
//! remote advertise `Wanted` on any branch?
//!
//! ## Why it exists
//!
//! GitHub aborts a parent push on a submodule path whose commit the remote
//! cannot serve, so a pin is written only after the remote has answered.
//! Asking over libgit2's own transport keeps the pass free of
//! `git ls-remote` and of a second process.
//!
//! ## What it refuses
//!
//! - A commit the remote does not advertise: `Ok(false)`, so the caller
//!   reports it and leaves the gitlink alone.
//! - A remote that cannot be reached: `Err`, so the caller reports the pin
//!   as unverified rather than guessing.
//!
//! Implementation detail: `Fn` is the only function here.

/// Whether the remote serves `Wanted` on any branch.
pub fn Fn(
	Handle:&git2::Repository,

	Url:&str,

	Wanted:git2::Oid,
) -> Result<bool, String> {
	let mut Remote =
		Handle.remote_anonymous(Url).map_err(|Cause| Cause.to_string())?;

	let mut Callbacks = git2::RemoteCallbacks::new();

	Callbacks.credentials(|_Url, Username, Allowed| {
		if Allowed.contains(git2::CredentialType::SSH_KEY) {
			return git2::Cred::ssh_key_from_agent(Username.unwrap_or("git"));
		}

		git2::Cred::default()
	});

	Remote
		.connect_auth(git2::Direction::Fetch, Some(Callbacks), None)
		.map_err(|Cause| Cause.to_string())?;

	let Served = Remote
		.list()
		.map_err(|Cause| Cause.to_string())?
		.iter()
		.any(|Each| Each.oid() == Wanted);

	Ok(Served)
}
