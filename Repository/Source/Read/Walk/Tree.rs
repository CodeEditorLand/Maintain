//! # Repository::Read::Walk::Tree: the repositories of one tree, root first
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Type<Vec<Repository::RepositoryRepository>>`:
//!   breadth-first walk of the repository owning `Root`, then every initialised
//!   submodule it declares, then every submodule those declare, up to depth
//!   `Cap`.
//! - `MUST` visit each resolved work tree once (mechanism: `BBTreeSet` on
//!   `Opened.Path`, the canonical work tree).
//! - `MUST` stop descending past `Cap::Const` (8) levels (mechanism: `if Depth
//!   >= Cap::Const { continue; }`).
//! - `MUST NOT` follow a submodule whose `Initialised` is false (mechanism: `if
//!   Each.Initialised`).
//! - Refuses the root's open failure as `Enum::Git` (mechanism:
//!   `Take_Ok_Unless` with `Depth > 0` false -> `return Err`).
//! - Refuses a submodule-list read failure as `Enum::Git` (mechanism: `?` on
//!   `Submodules::Fn`).
//!
//! ## Limits
//!
//! - Does not report a nested submodule that cannot be opened; it is skipped
//!   (mechanism: `Take_Ok_Unless` with `Depth > 0` -> `continue`).
//! - Does not fail when `Root` is not a directory; it returns an empty list.
//! - Does not follow a declared but absent submodule; `Submodules` reports it.
//! - Does not order the result by path; it is breadth-first discovery order.
//!
//! Because: every repository verb runs over the same set, so the walk is
//! defined once and no two verbs disagree about what the tree contains.
//!
//! Implementation detail: `Cap::Const` is used by `Fn` alone.

pub mod Cap;

/// Every repository of the tree rooted at `Root`, the root first.
///
/// # Errors
///
/// Returns `Enum::Git` when the root cannot be opened or a repository's
/// submodule list cannot be read.
pub fn Fn(Root: &Path) -> ErrorResultType<Vec<crate::RepositoryRepository>> {
	let mut Seen: BBTreeSet<PathBuf> = BBTreeSet::new();

	let mut Pending: VecDeque<(PathBuf, usize)> = VecDeque::new();

	let mut Found: Vec<crate::RepositoryRepository> = Vec::new();

	Pending.push_back((Root.to_path_buf(), 0));

	while let Some((At, Depth)) = Pending.pop_front() {
		if !At.is_dir() {
			continue;
		}

		// The root must open: a failure there is the caller's error. A
		// submodule that cannot be opened is already reported by `Submodules`
		// on its parent, and one broken checkout must not end the pass.
		let Opened = M!(Take_Ok_Unless(
			crate::Read::Locate::Open::Fn(&At),
			Opened,
			Depth > 0,
			continue,
			return Err(Error)
		));

		if !Seen.insert(Opened.Path.clone()) {
			continue;
		}

		let Base = Opened.Path.clone();

		let Nested = crate::Gitlink::Declare::Submodules::Fn(&Opened)?;

		Found.push(Opened);

		if Depth >= Cap::Const {
			continue;
		}

		for Each in Nested {
			if Each.Initialised {
				Pending.push_back((Base.join(&Each.Path), Depth + 1));
			}
		}
	}

	Ok(Found)
}

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeSet;
use ::Generator::Runtime::Error::Result::ErrorResultType;
