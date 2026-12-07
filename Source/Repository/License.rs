//! # Repository::License: one spelling for a repository's licence file
//!
//! ## What this is
//!
//! The `License` operation: every `license.txt` and `license.md` in the tree
//! renamed to `LICENSE`, in the directory it sits in.
//!
//! ## Why it exists
//!
//! Port of `Maintain/Move/license.sh`, which ran
//! `find . -iname license.txt -execdir mv {} LICENSE`. GitHub only detects a
//! licence file by a handful of spellings, and a vendored tree accumulates the
//! other ones - so one pass over the tree puts every repository on the spelling
//! that is recognised, and a tree that is already right is untouched.
//!
//! ## What it refuses
//!
//! - A build tree: `node_modules`, `.git`, `Target`, `target`, `dist` and
//!   `build` are pruned at descent, because a dependency's own licence file is
//!   not ours to rename.
//! - An overwrite: a directory that already holds a `LICENSE` is reported and
//!   left alone rather than losing one of the two files.
//! - A write on `--DryRun`: the renames are listed and nothing moves.
//!
//! Implementation detail: `Prune` and `Wanted` are used by `Fn` alone.

use std::path::Path;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report::{self, Word},
};

/// The name GitHub recognises.
const Canonical:&str = "LICENSE";

/// Rename every `license.txt` and `license.md` in the tree to `LICENSE`.
pub fn Fn(Root:&Path, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Tree::Fn(Root)?;

	Report::Line(Word::Repository, &["license", "rename"]);

	let mut Moved = 0usize;

	let mut Refused = 0usize;

	for Target in &Tree {
		// A repository with a `Parent` remote is a vendored fork: `Current`
		// is a byte-exact mirror of upstream, so a rename here would put our
		// convention into somebody else's tree.
		let Vendored = match git2::Repository::open(&Target.Path) {
			Ok(Handle) => Handle.find_remote("Parent").is_ok(),

			Err(_) => false,
		};

		if Vendored {
			continue;
		}

		// `filter_entry` takes a `'static` closure, so the walk's own root is
		// carried by value rather than borrowed from the tree.
		let Here = Target.Path.clone();

		let Stop = Here.clone();

		let Walk = ignore::WalkBuilder::new(&Here)
			.hidden(false)
			.git_ignore(false)
			.filter_entry(move |Each| !Prune(Each.path(), &Stop))
			.build();

		for Entry in Walk.flatten() {
			if !Entry.file_type().map(|Each| Each.is_file()).unwrap_or(false) {
				continue;
			}

			if !Wanted(Entry.path()) {
				continue;
			}

			let Directory = match Entry.path().parent() {
				Some(Found) => Found,

				None => continue,
			};

			let Target_ = Directory.join(Canonical);

			if Target_.exists() {
				Refused += 1;

				Report::Warn(
					&Entry.path().display().to_string(),
					Word::Skip,
					&format!("{} already exists", Canonical),
				);

				continue;
			}

			Moved += 1;

			Report::Detail(
				Word::Moved,
				&[
					&Entry.path().display().to_string(),
					&Target_.display().to_string(),
					match DryRun {
						true => "would rename",

						false => "renamed",
					},
				],
			);

			if DryRun {
				continue;
			}

			std::fs::rename(Entry.path(), &Target_).map_err(Enum::IO)?;
		}
	}

	Report::Detail(
		Word::Done,
		&[
			&Moved.to_string(),
			match DryRun {
				true => "to rename",

				false => "renamed",
			},
			&Refused.to_string(),
			"kept (LICENSE present)",
		],
	);

	Ok(())
}

/// Whether a path carries one of the spellings this pass renames.
fn Wanted(At:&Path) -> bool {
	let Name = At
		.file_name()
		.and_then(|Each| Each.to_str())
		.unwrap_or("")
		.to_ascii_lowercase();

	matches!(Name.as_str(), "license.txt" | "license.md")
}

/// Whether a directory is one the walk never enters.
///
/// A nested repository is pruned too: `Repository::Tree` visits it as its own
/// target, so descending into it here would report the same file twice.
fn Prune(At:&Path, Root:&Path) -> bool {
	let Name = At.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

	if matches!(
		Name,
		"node_modules"
			| ".git"
			| "Target"
			| "target"
			| "dist"
			| "build"
			| "Documentation"
			| "debug"
	) {
		return true;
	}

	At != Root && At.join(".git").exists()
}
