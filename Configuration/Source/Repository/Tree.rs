//! # Repository::Tree: the repositories of one tree, root first
//!
//! ## What this is
//!
//! The walk: the repository that owns the root, then every initialised
//! submodule it declares, then every submodule those declare.
//!
//! ## Why it exists
//!
//! Every repository verb runs over the same set. Defining that set once
//! means `Status`, `Hooks`, `Sync` and the rest cannot disagree about what
//! the tree contains, and a new verb gets the walk without restating it.
//!
//! ## What it refuses
//!
//! - A cycle: a submodule that points back at an ancestor is visited once,
//!   because the guard is the resolved work tree, not the spelling.
//! - An unbounded descent: the walk stops after a fixed depth, so a
//!   pathological layout cannot become an endless one.
//! - A declared but absent submodule: a submodule with no repository of its
//!   own, or one whose repository cannot be opened, is reported by `Submodules`
//!   and skipped here, because there is nothing to open. Only the root's
//!   failure ends the pass.
//!
//! Implementation detail: `Cap` is used by `Fn` alone.

use std::{
	collections::{BTreeSet, VecDeque},
	path::{Path, PathBuf},
};

use crate::Runtime::Error::Result::Type;

/// How deep the walk follows nested submodules before it stops.
const Cap:usize = 8;

/// Every repository of the tree rooted at `Root`, the root first.
pub fn Fn(Root:&Path) -> Type<Vec<crate::Repository::Struct>> {
	let mut Seen:BTreeSet<PathBuf> = BTreeSet::new();

	let mut Pending:VecDeque<(PathBuf, usize)> = VecDeque::new();

	let mut Found:Vec<crate::Repository::Struct> = Vec::new();

	Pending.push_back((Root.to_path_buf(), 0));

	while let Some((At, Depth)) = Pending.pop_front() {
		if !At.is_dir() {
			continue;
		}

		// The root must open: a failure there is the caller's error. A
		// submodule that cannot be opened is already reported by `Submodules`
		// on its parent, and one broken checkout must not end the pass.
		let Opened = match crate::Repository::Open::Fn(&At) {
			Ok(Opened) => Opened,

			Err(_) if Depth > 0 => continue,

			Err(Error) => return Err(Error),
		};

		if !Seen.insert(Opened.Path.clone()) {
			continue;
		}

		let Base = Opened.Path.clone();

		let Nested = crate::Repository::Submodules::Fn(&Opened)?;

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
