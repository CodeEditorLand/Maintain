//! # Repository::RemoteAccess::Access::Remote::Head: the branch a remote's HEAD names
//!
//! ## Contract
//!
//! - `Fn(Handle: &git2::Repository, Remote: &str) -> Option<String>`: connect
//!   to `Remote` with the crate credentials and return the advertised default
//!   branch ref name.
//! - Returns `None` when the remote cannot be found, connected, or advertises
//!   no default branch (mechanism: `Option` chain with `?`).
//!
//! ## Limits
//!
//! - Does not guess from local branches and does not fetch; it only reads the
//!   live advertisement.
//! - Does not fall back to a password prompt; credentials come from
//!   `Credentials`.

/// The ref name the remote's HEAD points at, or `None` when it advertises none.
pub fn Fn(Handle:&git2::Repository, Remote:&str) -> Option<String> {

	let mut Found = Handle.find_remote(Remote).ok()?;

	Found
		.connect_auth(git2::Direction::Fetch, Some(Credentials::Fn()), None)
		.ok()?
		.default_branch()
		.ok()?
		.as_str()
		.ok()
		.map(str::to_string)
}

use crate::Repository::RemoteAccess::Auth::Credentials;
