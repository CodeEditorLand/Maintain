//! # Repository::Remote::Push: one refspec pushed through the SSH agent
//!
//! ## What this is
//!
//! One push: the remote looked up, the refspec handed to libgit2, and the
//! SSH-agent callbacks attached.
//!
//! ## Why it exists
//!
//! `Save` and `Reset` pushed with three different refspec shapes but the
//! same five lines around them. One call means the credentials and the
//! error spelling are the same whichever verb pushes, and a force push is a
//! `+` in the refspec rather than a second code path.
//!
//! ## What it refuses
//!
//! - A silent failure: the libgit2 cause is returned, not dropped.
//! - A password prompt: the callbacks come from `Credentials`, so the agent
//!   answers or the push fails.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Repository::Credentials;

/// Push one refspec to one remote.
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
