//! # CLI::Eliminate::Process::Collect: the files the matcher selects
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Matcher:&GlobSet) -> Vec<PathBuf>`: return `Root` itself
//!   when it is a file, otherwise walk `Root` and keep every regular file whose
//!   path relative to the root matches `Matcher`.
//! - `MUST` prune `Target`, `target`, `node_modules`, `.git`, `Dependency` and
//!   `Documentation` before entering them (mechanism: `Keep` as the
//!   `Runtime::Walk` fence).
//! - `MUST NOT` follow symlinks or return a directory (mechanism:
//!   `Runtime::Walk` reads `DirEntry::file_type` and `Entry.File` filters).
//!
//! ## Limits
//!
//! - A single-file `Root` is returned without testing it against `Matcher`.
//! - A non-UTF-8 directory name is entered rather than pruned.
//! - Does not order the result; `Runtime::Walk` returns a sorted, de-duplicated
//!   list.
//!
//! Because: the relative path is what the glob is written against, and the
//! walk hands every entry one; a linked tree could be walked twice or cycle.

use std::path::{Path, PathBuf};

use globset::GlobSet;

use crate::Runtime::Walk::Entry::Struct as Entry;

/// Every file under `Root` that the matcher selects; a `Root` that is already
/// a file is returned as-is.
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
