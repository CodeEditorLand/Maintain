//! # CLI::Eliminate::Process::Collect::Fn: the files the matcher selects
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Matcher:&GlobSet) -> Vec<PathBuf>`: return `Root` itself
//!   when it is a file, otherwise walk `Root` and keep every regular file whose
//!   path relative to the root matches `Matcher`.
//! - `MUST` prune build outputs and vendored trees before entering them
//!   (mechanism: `Runtime::Walk::Skip::Keep::Fn` as the `Runtime::Walk` fence);
//!   generated trees are walked because their emitters ran the Eliminate stage.
//! - `MUST NOT` follow symlinks or return a directory (mechanism:
//!   `Runtime::Walk` reads `DirEntry::file_type` and `Entry.File` filters).
//!
//! ## Limits
//!
//! - A single-file `Root` is returned without testing it against `Matcher`.
//! - A non-UTF-8 directory name is entered rather than pruned.
//! - Does not order the result; `Runtime::Walk` returns a sorted, de-duplicated
//!   list.

/// Every file under `Root` that the matcher selects; a `Root` that is already
/// a file is returned as-is.
pub(in crate::CLI::Eliminate::Process) fn Fn(
	Root:&Path,

	Matcher:&GlobSet,
) -> Vec<PathBuf> {

	match Root.is_file() {
		true => return vec![Root.to_path_buf()],

		false => {},
	}

	crate::Runtime::Walk::Fn::Fn(
		Root,

		|Entry:&Entry| {
			match Entry.Name.to_str() {
				Some(Name) => super::Keep::Fn(Name),

				None => true,
			}
		},

		|Entry:&Entry| Entry.File && Matcher.is_match(&Entry.Relative),
	)
	.Paths
}

use std::path::{Path, PathBuf};

use globset::GlobSet;

use crate::Runtime::Walk::Entry::Struct as Entry;
