//! # Repository::Upkeep::Health::CommitGraph: write the commit-graph cache
//!
//! ## Contract
//!
//! - `Fn(Target, DryRun) -> Type<String>`: on `DryRun` returns `"would run git
//!   commit-graph write --reachable"`; otherwise runs `git commit-graph write
//!   --reachable --changed-paths` in `Target.Path` through
//!   `Runtime::Command::Run::Fn` and returns `Outcome::Fn("commit-graph write",
//!   &Done)`.
//! - `MUST NOT` write when `DryRun` is true (mechanism: early return before
//!   `Command::Run::Fn`).
//! - `MUST` route the call through `Runtime::Command` (mechanism: the seam call
//!   is the whole body).
//!
//! ## Limits
//!
//! - Does not handle a command failure itself; an error from
//!   `Runtime::Command::Run::Fn` propagates to the caller.
//! - Does not use libgit2; `git` is the producer for the on-disk format.
//!
//! Because: libgit2 has no producer for the commit-graph file, so the write
//! shells out through the command seam.

/// Write the commit graph of `Target`.
///
/// # Errors
///
/// Returns an error from `Runtime::Command::Run::Fn` when
/// `git commit-graph write` fails.
pub fn Fn(
	Target: &crate::RepositoryRepository,

	DryRun: bool,
) -> ErrorResultType<String> {
	if DryRun {
		return Ok("would run git commit-graph write --reachable".to_string());
	}

	let Done = ::Runtime::Command::Run::Fn(
		"git",
		&["commit-graph", "write", "--reachable", "--changed-paths"],
		&Target.Path,
	)?;

	Ok(crate::Read::Command::Outcome::Fn("commit-graph write", &Done))
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
