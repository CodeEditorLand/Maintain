//! # Repository::RemoteAccess::Access::Upstream: the remote and branch HEAD tracks
//!
//! ## Contract
//!
//! - `Fn(Handle:&git2::Repository) -> Option<(String, String)>`: return the
//!   `(remote, branch)` pair parsed from `refs/remotes/<remote>/<branch>` of
//!   the current branch's upstream, or `None`.
//! - `MUST` accept only a remote-tracking upstream (mechanism: `strip_prefix`
//!   on `refs/remotes/` -> `Option`).
//!
//! ## Limits
//!
//! - Does not distinguish a detached HEAD from a branch with no upstream; both
//!   return `None`.
//! - Does not verify that the remote-tracking ref exists in the object store.
//! - Does not handle a remote name containing `/`; `split_once('/')` takes the
//!   first segment as the remote.
//!
//! Because: a push destination and a pull destination must not disagree about
//! which branch is tracked.

/// The remote and branch this repository's HEAD tracks.
pub fn Fn(Handle:&git2::Repository) -> Option<(String, String)> {

	let Branch = git2::Branch::wrap(Handle.head().ok()?);

	let Upstream = Branch.upstream().ok()?;

	let Name = Upstream.name().ok()?;

	let Rest = Name.strip_prefix("refs/remotes/")?;

	let (Remote, Branch) = Rest.split_once('/')?;

	Some((Remote.to_string(), Branch.to_string()))
}
