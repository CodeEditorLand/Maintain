//! # Repository::Upkeep::Mirror::Advance: pin, commit, push and sync, deepest first
//!
//! ## Contract
//!
//! - `Fn(Root, Whole, DryRun) -> Type<()>`: for every repository in
//!   `Scope::Fn`, sorted deepest first, pins from its children, then on a real
//!   run commits moved gitlinks with `Save::Pinned` and syncs `.gitmodules`
//!   with `Sync::Fn(..., false)`; on `DryRun` it calls `Sync::Fn(..., true)`
//!   and prints the plan.
//! - `MUST` process repositories deepest first so a parent sees the child's new
//!   HEAD (mechanism: `sort_by` on `Depth::Fn`).
//! - `MUST NOT` write when `DryRun` is true (mechanism: `DryRun` branch skips
//!   `Save::Pinned` and the non-dry `Sync`).
//!
//! ## Limits
//!
//! - Does not decide whether a pin or commit is possible; `Pin`, `Save` and
//!   `Sync` own their refusals and reporting.
//! - Does not report a repository with nothing pinned specially.
//!
//! Because: `Save`'s staged-path discovery reads libgit2 statuses and
//! `ignore = all` hides gitlink changes, so `Save::Pinned` reads the index
//! directly and commits the moved gitlinks by path.

/// Advance every repository's submodule chain, deepest first.
///
/// # Errors
///
/// Returns an error from `Scope::Fn`, `Pin::Fn`, `Save::Pinned` or `Sync::Fn`.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let mut Tree = crate::Repository::Read::Locate::Scope::Fn(Root, Whole)?;

	Tree.sort_by(|Left, Right| {
		Depth::Fn(&Right.Path)
			.cmp(&Depth::Fn(&Left.Path))
			.then_with(|| Left.Path.cmp(&Right.Path))
	});

	Report::Line(Word::Upstream, &["advance"]);

	for Target in &Tree {
		crate::Repository::Gitlink::Sync::Pin::Fn(&Target.Path, false, DryRun)?;

		if DryRun {
			let Synced =
				crate::Repository::Gitlink::Sync::Sync::Fn(Target, true)?;

			Report::Detail(Word::Submodule, &[&Target.Name, &Synced]);

			continue;
		}

		let Saved =
			crate::Repository::Upkeep::Commit::Save::Record::Pinned::Fn(
				Target,
			)?;

		Report::Detail(Word::Save, &[&Target.Name, &Saved]);

		let Synced = crate::Repository::Gitlink::Sync::Sync::Fn(Target, false)?;

		Report::Detail(Word::Submodule, &[&Target.Name, &Synced]);
	}

	Ok(())
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Repository::Read::Walk::Depth,
};
use ::Runtime::Report;
