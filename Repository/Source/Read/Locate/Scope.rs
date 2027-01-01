//! # Repository::Read::Locate::Scope: the repositories one invocation covers
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Tree:bool) ->
//!   Type<Vec<Repository::RepositoryRepository>>`: return the one repository
//!   that owns `Root`, or - when `Tree` is true - the repository owning `Root`
//!   and every initialised submodule below it.
//! - `MUST` return only the repository that owns `Root` when `Tree` is false
//!   (mechanism: `match Tree` -> `Open::Fn`).
//! - `MUST` use `Tree::Fn` for the whole-tree answer, never a second walk
//!   (mechanism: `match Tree` -> `Tree::Fn`).
//! - Refuses an open or walk failure by returning it (mechanism: `Result` via
//!   `?`).
//!
//! ## Limits
//!
//! - Does not read the working directory; the caller supplies `Root`.
//! - Does not decide whether a verb may be scoped; the caller passes `Tree`.
//!
//! Because: a repository verb writes a repository's own state, so the default
//! scope is the one repository owning `Root` and the whole tree is an explicit
//! choice.

/// The repositories `Tree` asks for: the tree, or the one that owns `Root`.
///
/// # Errors
///
/// Returns the error from `Open::Fn` or `Tree::Fn`.
pub fn Fn(
	Root: &Path,

	Tree: bool,
) -> ErrorResultType<Vec<crate::RepositoryRepository>> {
	match Tree {
		true => crate::Read::Walk::Tree::Fn(Root),

		false => Ok(vec![crate::Read::Locate::Open::Fn(Root)?]),
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
