//! # Repository::Read::Locate::Open::Toplevel: the work tree of an open repository
//!
//! ## Contract
//!
//! - `Fn(Handle: &git2::Repository) -> Type<Repository::RepositoryRepository>`:
//!   return the canonical work-tree path and its report name for an open
//!   repository.
//! - Refuses a bare repository with `Enum::Refused` (mechanism:
//!   `Option::ok_or_else` on `Handle.workdir()`).
//! - Refuses a path that cannot be canonicalised as `Enum::IO` (mechanism:
//!   `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Does not verify that the work tree still exists after canonicalisation
//!   beyond what `canonicalize` checks.
//! - Does not address the `.git` directory; the work tree is returned instead.

/// The work tree of an open repository, never the `.git` directory.
///
/// # Errors
///
/// Returns `Enum::Refused` for a bare repository and `Enum::IO` when the
/// work tree cannot be canonicalised.
pub fn Fn(
	Handle: &git2::Repository,
) -> ErrorResultType<crate::RepositoryRepository> {
	let Work = Handle.workdir().ok_or_else(|| {
		RuntimeErrorEnum::Refused(
			"a bare repository has no work tree".to_string(),
		)
	})?;

	let Root = Work.canonicalize().map_err(RuntimeErrorEnum::IO)?;

	Ok(crate::RepositoryRepository { Name: super::Name::Fn(&Root), Path: Root })
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
