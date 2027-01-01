//! # Repository::Upkeep::Health::PruneRemote: drop the tracking references a remote no longer has
//!
//! ## Contract
//!
//! - `Fn(Target: &Repository::RepositoryRepository, DryRun: bool) ->
//!   Type<String>`: prune stale tracking references for every remote of
//!   `Target`, returning a status line.
//! - `MUST NOT` contact any remote when `DryRun` is true (mechanism: early
//!   `return` before `find_remote`/`prune`).
//! - `MUST NOT` fail the whole call on one remote's failure; each remote's
//!   result is joined into the status line (mechanism: `match` on
//!   `Remote.prune`).
//! - Refuses a handle-open or remote-list failure as `Enum::Git` (mechanism:
//!   `Result` via `?` and `map_err`).
//!
//! ## Limits
//!
//! - Does not prune a remote that cannot be looked up; that remote's error is
//!   included in the status string.
//! - Does not return an error for an unreachable remote; the failure is text in
//!   the status line.

/// Prune the stale tracking references of every remote of `Target`.
///
/// # Errors
///
/// Returns `Enum::Git` when the repository cannot be opened or its remote list
/// cannot be read.
pub fn Fn(
	Target: &crate::RepositoryRepository,

	DryRun: bool,
) -> ErrorResultType<String> {
	let Handle = crate::Read::Locate::Handle::Fn(Target)?;

	let Declared = Handle.remotes().map_err(|Cause| {
		RuntimeErrorEnum::Git(format!(
			"remotes {}: {}",
			Target.Path.display(),
			Cause
		))
	})?;

	let Names: Vec<String> = Declared
		.iter()
		.filter_map(|Each| Each.ok())
		.map(|Name| Name.to_string())
		.collect();

	if Names.is_empty() {
		return Ok("no remotes, left alone".to_string());
	}

	if DryRun {
		return Ok(format!("would prune {}", Names.join(", ")));
	}

	let Done: Vec<String> = Names
		.into_iter()
		.map(|Name| {
			let mut Remote = M!(Take_Ok_Or(
				Handle.find_remote(&Name),
				Found,
				Cause,
				return format!("{}: {}", Name, Cause)
			));

			match Remote.prune(None) {
				Ok(()) => format!("{} pruned", Name),

				Err(Cause) => format!("{} failed: {}", Name, Cause),
			}
		})
		.collect();

	Ok(Done.join("; "))
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
