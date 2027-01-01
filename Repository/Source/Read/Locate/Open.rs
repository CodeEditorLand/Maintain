//! # Repository::Read::Locate::Open: find the repository that owns a directory
//!
//! ## Contract
//!
//! - `Fn(From: &Path) -> Type<Repository::RepositoryRepository>`: discover the repository
//!   containing `From` and return its canonical work tree.
//! - Refuses a discovery failure as `Enum::Git` (mechanism: `Result` via
//!   `map_err`).
//! - Refuses a bare repository and an uncanonicalisable path through
//!   `Toplevel::Fn` (mechanism: `Result` from `Toplevel::Fn` via `?`).
//!
//! ## Limits
//!
//! - Does not check that `From` exists before asking libgit2.
//! - Does not choose a repository from a working-directory guess; the caller
//!   supplies `From`.

pub mod Name;

pub mod Toplevel;

/// Discover the repository that owns `From`.
///
/// # Errors
///
/// Returns `Enum::Git` when discovery fails, `Enum::Refused` for a bare
/// repository, or `Enum::IO` when the work tree cannot be canonicalised.
pub fn Fn(From:&Path) -> ErrorResultType<crate::RepositoryRepository> {

	let Handle = git2::Repository::discover(From).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!("discover {}: {}", From.display(), Cause))
	})?;

	Toplevel::Fn(&Handle)
}

use std::path::Path;

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};
