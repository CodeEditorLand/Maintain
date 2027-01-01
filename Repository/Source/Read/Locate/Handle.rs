//! # Repository::Read::Locate::Handle: the one open of a repository's work tree
//!
//! ## Contract
//!
//! - `Fn(Target: &Repository::RepositoryRepository) -> Type<git2::Repository>`:
//!   open the work tree at `Target.Path` with libgit2.
//! - Refuses a failed open as `Enum::Git` carrying the path and the libgit2
//!   cause (mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Does not discover a repository by walking up from a directory;
//!   `Target.Path` must already be a work tree.
//! - Does not verify that `Target.Path` is the work-tree root rather than a
//!   subdirectory.

/// Open the work tree one repository value names.
///
/// # Errors
///
/// Returns `Enum::Git` when libgit2 cannot open `Target.Path`.
pub fn Fn(
	Target: &crate::RepositoryRepository,
) -> ErrorResultType<git2::Repository> {
	git2::Repository::open(&Target.Path).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!(
			"open {}: {}",
			Target.Path.display(),
			Cause
		))
	})
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
