//! # Repository::Transport::Promisors: the anonymous promisor remotes
//!
//! ## What this is
//!
//! The remote names a partial clone records by URL: a configuration section
//! whose name is the URL and whose keys are `promisor` and
//! `partialclonefilter`, with no `url` key for libgit2 to list.
//!
//! ## Why it exists
//!
//! `git remote -v` never shows such a remote, and libgit2's remote list
//! cannot either, so a transport pass that only walked the listed remotes
//! would leave one HTTPS URL behind. Reading the local configuration
//! directly is the only way to see it.
//!
//! ## What it refuses
//!
//! - A non-local entry: only the repository's own configuration is renamed,
//!   so a global promisor is not touched.
//! - A duplicate name: the result is a `BTreeSet`, so one section is one
//!   entry.
//!
//! Implementation detail: `Fn` is the only function here.

use std::collections::BTreeSet;

use crate::Runtime::Error::{Enum, Result::Type};

/// The anonymous promisor remotes a partial clone records by URL.
pub fn Fn(Handle:&git2::Repository) -> Type<Vec<String>> {
	let Settings = Handle.config().map_err(|Cause| {
		Enum::Git(format!("config: {}", Cause))
	})?;

	let mut Entries = Settings.entries(None).map_err(|Cause| {
		Enum::Git(format!("entries: {}", Cause))
	})?;

	let mut Found:BTreeSet<String> = BTreeSet::new();

	while let Some(Each) = Entries.next() {
		let Entry = match Each {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		if Entry.level() != git2::ConfigLevel::Local {
			continue;
		}

		let Name = match Entry.name() {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		let Some(Remote) = Name
			.strip_prefix("remote.")
			.and_then(|Each| Each.strip_suffix(".promisor"))
		else {
			continue;
		};

		Found.insert(Remote.to_string());
	}

	Ok(Found.into_iter().collect())
}
