//! # Repository::Upkeep::Health::Garbage: pack loose objects and expire unreachable ones
//!
//! ## Contract
//!
//! - `Fn(Target: &Repository::RepositoryRepository, DryRun: bool) ->
//!   Type<String>`: run `git gc --prune=now` in `Target.Path` and return the
//!   outcome line, or the plan line on `DryRun`.
//! - `MUST NOT` spawn a process when `DryRun` is true (mechanism: early
//!   `return`).
//! - Refuses a failed command invocation as `Err` (mechanism: `Result` from
//!   `Runtime::Command::Run::Fn` via `?`).
//!
//! ## Limits
//!
//! - Does not pack with libgit2; it depends on `git` being on `PATH`.
//! - Does not treat a non-zero exit as an error;
//!   `Repository::Read::Command::Outcome::Fn` folds it into the returned line.
//!
//! Because: libgit2 cannot repack an existing store or expire unreachable
//! objects.

/// Run `git gc --prune=now` for `Target` and return the outcome line.
///
/// # Errors
///
/// Returns an error when the command seam cannot run `git`.
pub fn Fn(
	Target: &crate::RepositoryRepository,

	DryRun: bool,
) -> ErrorResultType<String> {
	if DryRun {
		return Ok("would run git gc --prune=now".to_string());
	}

	let Done = ::Runtime::Command::Run::Fn(
		"git",
		&["gc", "--prune=now"],
		&Target.Path,
	)?;

	Ok(crate::Read::Command::Outcome::Fn("gc --prune=now", &Done))
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
