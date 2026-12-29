//! # Repository::Upkeep::Commit::Save: commit, push and pull every repository of the tree
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Whole:bool, DryRun:bool) -> Type<()>`: for every
//!   repository in `Scope::Fn`, commit the staged paths one directory at a time
//!   from a tree built beside the real index, then push and fast-forward.
//! - `Pinned(Target:&Repository::Struct) -> Type<String>`: commit the moved
//!   gitlinks of one repository in a single commit and push the branch,
//!   returning a summary line.
//! - `MUST` build each commit's tree from a copy of the real index, never from
//!   a re-hash of the work tree (mechanism: `fs::copy` of the index file into
//!   the system temporary directory, removed after `Write::TreeOf::Fn`).
//! - `MUST NOT` spawn a process: add, commit, push and pull are all `git2`
//!   calls (mechanism: no `Runtime::Command` call in the file).
//! - `MUST NOT` commit a path the index does not report as staged (mechanism:
//!   `Write::Staged::Fn` filters on the `INDEX_*` status bits).
//! - `MUST NOT` commit a repository with an unresolved conflict; it is warned
//!   and left alone (mechanism: `Index::has_conflicts` -> early `return`).
//! - `MUST NOT` force a pull: a diverged branch is warned and left alone
//!   (mechanism: `graph_descendant_of` check -> early `return`), and the
//!   checkout is `Options.safe()`.
//! - Refuses an index, status, tree, commit, reference or copy failure as
//!   `Enum::Git` or `Enum::IO` (mechanism: `Result` via `map_err` and `?`).
//!
//! ## Limits
//!
//! - Does not stage anything: `Write::Staged::Fn` reads the existing index
//!   only.
//! - Does not rebase or merge a diverged branch.
//! - Does not continue after a repository fails; `Write::One::Fn`'s error ends
//!   the pass.
//! - Does not report a push or fetch failure as an error; it is warned.
//! - Does not build one commit for the whole tree; a save is one commit per
//!   directory, deepest first, and `Record::Pinned::Fn` one commit for the
//!   gitlinks.
//!
//! Because: a partially staged file is the case that decides the mechanism -
//! the work tree may hold content the index does not, so building each commit
//! from the index's own entries keeps the staged bytes and never moves the
//! author's index.
//!
//! Cohesive mechanism: `Fn`, `Record::Pinned::Fn` and the private helpers share
//! the sparse-index commit path; `Write::Sparse::Fn` calls `Write::TreeOf::Fn`,
//! which calls `Group::HeadTree::Fn`, `Group::Groups::Fn` calls
//! `Group::Depth::Fn`, and `Record::Message::Fn` calls `Group::Label::Fn`, so
//! splitting them would move that state across module boundaries.
//! `Record::Pinned::Fn` is the separate gitlink commit path `Advance` calls.

pub mod Group;

pub mod Record;

pub mod Remote;

pub mod Write;

/// Save every repository of the tree.
///
/// # Errors
///
/// Returns an error when the scope cannot be resolved, or when a repository's
/// handle, status, index, tree, commit or reference fails.
pub fn Fn(LandRoot:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Read::Locate::Scope::Fn(LandRoot, Whole)?;

	Report::Line(
		Word::Save,
		&["repositories", &Tree.len().to_string(), "git2", "sparse"],
	);

	let mut Saved = 0usize;

	for Target in &Tree {
		Report::Detail(Word::Repository, &[&Target.Path.display().to_string()]);

		crate::Repository::Upkeep::Commit::Save::Write::One::Fn(
			Target, DryRun,
		)?;

		Saved += 1;
	}

	Report::Detail(Word::Done, &[&Saved.to_string(), "processed"]);

	Ok(())
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;
