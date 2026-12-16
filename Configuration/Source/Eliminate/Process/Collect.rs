//! # Eliminate::Process::Collect: the files the matcher selects
//!
//! ## What this is
//!
//! The candidate list: a single file is its own answer, and a directory is
//! walked without following links, keeping only regular files whose path
//! relative to the root matches.
//!
//! ## Why it exists
//!
//! The relative path is what the glob is written against, and the walk hands
//! every entry one, so the match needs no strip of its own. The engine is
//! `prun`'s: one walker for every pass in this crate, parallel, and pruned at
//! the directory rather than filtered after the fact. Symlinks are not
//! followed because a linked tree can be walked twice or cycle.
//!
//! ## What it refuses
//!
//! - A followed link: the walk stays inside the root.
//! - A directory in the list: only regular files are kept.
//! - A path outside the glob: the matcher decides.
//! - A vendor or build directory: `Target`, `target`, `node_modules`, `.git`,
//!   `Dependency` and `Documentation` are never entered, so a run from the
//!   Land root does not parse vendored crates or generated files.

use std::path::{Path, PathBuf};

use globset::GlobSet;

use crate::Runtime::Walk::Entry::Struct as Entry;

/// Every file under `Root` that the matcher selects.
pub(super) fn Fn(Root:&Path, Matcher:&GlobSet) -> Vec<PathBuf> {
	match Root.is_file() {
		true => return vec![Root.to_path_buf()],

		false => {},
	}

	crate::Runtime::Walk::Fn(
		Root,
		|Entry:&Entry| {
			match Entry.Name.to_str() {
				Some(Name) => Keep(Name),

				None => true,
			}
		},
		|Entry:&Entry| Entry.File && Matcher.is_match(&Entry.Relative),
	)
	.Paths
}

/// Whether the walk may enter one directory name.
fn Keep(Name:&str) -> bool {
	!matches!(
		Name,
		"Target"
			| "target"
			| "node_modules"
			| ".git"
			| "Dependency"
			| "Documentation"
	)
}
