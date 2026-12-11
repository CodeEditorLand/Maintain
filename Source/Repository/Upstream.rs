//! # Repository::Upstream: the remote and branch HEAD tracks
//!
//! ## What this is
//!
//! The `(remote, branch)` pair behind the current branch's upstream, parsed
//! from `refs/remotes/<remote>/<branch>`.
//!
//! ## Why it exists
//!
//! `Save` used this pair to push and to fast-forward, and it parsed the
//! remote-tracking ref itself. One definition means a push destination and a
//! pull destination cannot disagree about which branch is tracked.
//!
//! ## What it refuses
//!
//! - A branch with no upstream: `None`, so the caller can fall back to
//!   `Source` or report that there is nowhere to push.
//! - A non-remote upstream ref: `None`, because a local branch is not a
//!   remote destination.
//!
//! Implementation detail: `Fn` is the only function here.

/// The remote and branch this repository's HEAD tracks.
pub fn Fn(Handle:&git2::Repository) -> Option<(String, String)> {
	let Head = Handle.head().ok()?;

	let Branch = git2::Branch::wrap(Head);

	let Upstream = Branch.upstream().ok()?;

	let Name = Upstream.name().ok()??;

	let Rest = Name.strip_prefix("refs/remotes/")?;

	let (Remote, Branch) = Rest.split_once('/')?;

	Some((Remote.to_string(), Branch.to_string()))
}
