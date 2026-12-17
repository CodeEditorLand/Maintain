//! # Repository::Advance: pin, commit, push and sync, deepest first
//!
//! ## What this is
//!
//! The `Advance` operation: every repository of the tree, deepest first,
//! pinned from its children, committed with the moved gitlinks, pushed to
//! its fork, and synced from its own `.gitmodules`.
//!
//! ## Why it exists
//!
//! A pin only advances a chain if the parent commits the gitlink before the
//! grandparent reads it: a tree-wide `Pin` stages every level against the
//! HEADs it saw at the start, so committing afterwards leaves each
//! grandparent pointing at a pre-commit parent. This operation interleaves
//! the commit and push inside the bottom-up walk, so the next repository up
//! sees the child's new HEAD and its `Served` check can verify it.
//!
//! The commit cannot be `Save`: its staged-path discovery reads libgit2
//! statuses, and `ignore = all` hides the gitlink change. `Save::Pinned`
//! reads the index directly and commits the moved gitlinks by path.
//!
//! ## What it refuses
//!
//! - A repository with nothing pinned: reported and left alone; no empty commit
//!   is written.
//! - A child whose commit the remote does not serve: `Pin` reports it and
//!   leaves the gitlink alone, so the parent is not advanced over it.
//! - A repository with no upstream: committed locally and reported, because the
//!   parent cannot pin a commit that was never pushed.
//! - A write on `--DryRun`: the pins and the sync are printed and nothing
//!   moves.
//!
//! Implementation detail: `Fn` is the only function here.

use std::path::Path;

use crate::{
	Repository::Depth,
	Runtime::{
		Error::Result::Type,
		Report,
	},
};
use ::Report::Word;

/// Advance every repository's submodule chain, deepest first.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let mut Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Tree.sort_by(|Left, Right| {
		Depth::Fn(&Right.Path)
			.cmp(&Depth::Fn(&Left.Path))
			.then_with(|| Left.Path.cmp(&Right.Path))
	});

	Report::Line(Word::Upstream, &["advance"]);

	for Target in &Tree {
		crate::Repository::Pin::Fn(&Target.Path, false, DryRun)?;

		if DryRun {
			let Synced = crate::Repository::Sync::Fn(Target, true)?;

			Report::Detail(Word::Submodule, &[&Target.Name, &Synced]);

			continue;
		}

		let Saved = crate::Repository::Save::Pinned(Target)?;

		Report::Detail(Word::Save, &[&Target.Name, &Saved]);

		let Synced = crate::Repository::Sync::Fn(Target, false)?;

		Report::Detail(Word::Submodule, &[&Target.Name, &Synced]);
	}

	Ok(())
}
