//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/Tree.rs
//=============================================================================//
// Module: Tree
//
// Brief Description: The repositories of one tree, root first.
//
// WHY THIS EXISTS:
// ================
//
// Every repository verb runs over the same set: the repository that owns
// the root, then every submodule it declares, then every submodule those
// declare. Defining that set once means `status`, `hooks`, `sync` and the
// rest cannot disagree about what the tree contains, and a new verb gets
// the walk without restating it.
//
// WHAT IT REFUSES:
// ================
//
// - A cycle: a submodule that points back at an ancestor is visited once,
//   because the guard is the resolved work tree, not the spelling.
// - An unbounded descent: the walk stops after a fixed depth, so a
//   pathological layout cannot become an endless one.
// - A declared but absent submodule: a submodule with no repository of its
//   own is reported by `Submodules` and skipped here, because there is
//   nothing to open.
//=============================================================================//

use std::collections::{BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

use crate::Interface::{Error::Result, Git::Repository::Repository};

/// How deep the walk follows nested submodules before it stops.
const Cap:usize = 8;

/// Every repository of the tree rooted at `Root`, the root first.
pub fn Fn(Root:&Path) -> Result<Vec<Repository>> {
	let mut Seen:BTreeSet<PathBuf> = BTreeSet::new();
	let mut Pending:VecDeque<(PathBuf, usize)> = VecDeque::new();
	let mut Found:Vec<Repository> = Vec::new();

	Pending.push_back((Root.to_path_buf(), 0));

	while let Some((At, Depth)) = Pending.pop_front() {
		if !At.is_dir() {
			continue;
		}

		let Opened = crate::Function::Git::Open::Discover(&At)?;

		if !Seen.insert(Opened.Path.clone()) {
			continue;
		}

		let Base = Opened.Path.clone();
		let Nested = crate::Function::Git::Submodules::Fn(&Opened)?;

		Found.push(Opened);

		if Depth >= Cap {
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
