//! # Repository::RemoteAccess::Auth::Origin: every `origin` remote renamed to `Source`
//!
//! ## Contract
//!
//! - `Fn(Target: &Repository::RepositoryRepository, DryRun: bool) ->
//!   Type<String>`: rename `origin` to `Source` when `origin` exists and
//!   `Source` does not, returning a status line.
//! - `MUST NOT` rename when both `origin` and `Source` exist or when `origin`
//!   is absent (mechanism: `match` on `(HasOrigin, HasSource)`).
//! - `MUST NOT` rename when `DryRun` is true (mechanism: `match DryRun`).
//! - Refuses a handle-open or rename failure as `Enum::Git` (mechanism:
//!   `Result` via `?` and `map_err`).
//!
//! ## Limits
//!
//! - Does not delete or re-add a remote; only libgit2's rename is used.
//! - Does not fail when libgit2 reports leftover refspec problems; those are
//!   returned in the status string.

/// Rename every repository's `origin` remote to `Source`.
///
/// # Errors
///
/// Returns `Enum::Git` when the repository cannot be opened or the rename
/// fails.
pub fn Fn(
	Target: &crate::RepositoryRepository,

	DryRun: bool,
) -> ErrorResultType<String> {
	let Handle = crate::Read::Locate::Handle::Fn(Target)?;

	match (
		Handle.find_remote("origin").is_ok(),
		Handle.find_remote("Source").is_ok(),
	) {
		(false, _) => Ok("no origin, left alone".to_string()),

		(true, true) => {
			Ok("origin and Source both present, left alone".to_string())
		},

		(true, false) => {
			match DryRun {
				true => Ok("would rename origin to Source".to_string()),

				false => {
					let Problems = Handle
						.remote_rename("origin", "Source")
						.map_err(|Cause| {
							RuntimeErrorEnum::Git(format!(
								"rename origin {}: {}",
								Target.Name, Cause
							))
						})?;

					match Problems.len() {
						0 => Ok("renamed origin to Source".to_string()),

						Count => {
							let Named: Vec<String> = Problems
								.iter()
								.filter_map(|Each| Each.ok())
								.map(|Each| Each.to_string())
								.collect();

							Ok(format!(
								"renamed origin to Source, {} refspec(s) \
								 left: {}",
								Count,
								Named.join(", ")
							))
						},
					}
				},
			}
		},
	}
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
