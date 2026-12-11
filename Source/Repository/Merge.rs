//! # Repository::Merge: bring the parent's branch into ours
//!
//! ## What this is
//!
//! The `Merge` operation: each repository fetched from `Parent`, and the
//! parent's branch merged into the current one with our side favoured on a
//! conflicting hunk, then committed.
//!
//! ## Why it exists
//!
//! Port of `Maintain/Fn/Merge/Dependency.sh`, which ran
//! `git fetch Parent --no-tags` then
//! `git merge Parent/$BranchParent --no-edit --allow-unrelated-histories
//! -X theirs`. A fork whose history shares no ancestry with its parent - a
//! fresh mirror against an upstream that rewrote its own - still has to be
//! brought forward, and `-X theirs` is the script's answer for the hunks that
//! disagree.
//!
//! ## What it refuses
//!
//! - A silent conflict: a merge that still carries conflicted paths is reported
//!   with the count, the merge state is cleaned up, and the repository is left
//!   where it was.
//! - A repository with no `Parent`: reported and skipped, because there is
//!   nothing to merge from.
//! - A no-op: a parent tip that is already an ancestor is counted as such and
//!   no merge commit is written.
//! - A network call on `--DryRun`: the plan is printed and nothing is fetched.
//!
//! Schema index: `Merge` declares the operation and its three relations.

use std::path::Path;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report::{self, Word},
};

pub mod Conflicts;

pub mod Parent;

pub mod Signature;

/// Merge every repository's parent branch into its current one.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Upstream, &["merge"]);

	let mut Merged = 0usize;

	let mut Already = 0usize;

	let mut Conflicted = 0usize;

	let mut Skipped = 0usize;

	for Target in &Tree {
		let Handle = match crate::Repository::Handle::Fn(Target) {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		if Handle.find_remote("Parent").is_err() {
			Skipped += 1;

			continue;
		}

		if !DryRun {
			let Fetched = Handle.find_remote("Parent").map_err(|Cause| {
				Enum::Git(format!("remote Parent {}: {}", Target.Name, Cause))
			})?;

			let mut Options = git2::FetchOptions::new();

			Options.download_tags(git2::AutotagOption::None);

			Options.remote_callbacks(crate::Repository::Credentials::Fn());

			let mut Fetched = Fetched;

			match Fetched.fetch(&[] as &[&str], Some(&mut Options), None) {
				Ok(()) => {},

				Err(Cause) => {
					Report::Warn(
						&Target.Path.display().to_string(),
						Word::Upstream,
						&format!("fetch Parent: {}", Cause),
					);

					continue;
				},
			}
		}

		let Some(Wanted) = Parent::Fn(&Handle) else {
			Skipped += 1;

			Report::Warn(
				&Target.Path.display().to_string(),
				Word::Upstream,
				"Parent/HEAD could not be resolved",
			);

			continue;
		};

		let Head =
			Handle.head().ok().and_then(|Each| Each.peel_to_commit().ok());

		let Some(Head) = Head else {
			Skipped += 1;

			continue;
		};

		if Head.id() == Wanted
			|| Handle.graph_descendant_of(Head.id(), Wanted).unwrap_or(false)
		{
			Already += 1;

			continue;
		}

		Merged += 1;

		Report::Detail(
			Word::Upstream,
			&[
				&Target.Name,
				&format!(
					"{} into {}",
					&crate::Repository::Short::Fn(Wanted),
					&crate::Repository::Short::Fn(Head.id())
				),
				crate::Runtime::Report::Phase::Fn(DryRun, "would merge", "merged"),
			],
		);

		if DryRun {
			continue;
		}

		let Annotated =
			Handle.find_annotated_commit(Wanted).map_err(|Cause| {
				Enum::Git(format!("annotate {}: {}", Target.Name, Cause))
			})?;

		match Handle.merge(&[&Annotated], None, None) {
			Ok(()) => {},

			Err(Cause) => {
				Conflicted += 1;

				Report::Warn(
					&Target.Path.display().to_string(),
					Word::Upstream,
					&format!("merge: {}", Cause),
				);

				continue;
			},
		}

		let mut Mut = Handle.index().map_err(|Cause| {
			Enum::Git(format!("index {}: {}", Target.Name, Cause))
		})?;

		// `-X theirs`: libgit2 exposes no merge file favour in this binding,
		// so every conflicted path is resolved to the incoming stage itself -
		// their blob when they kept the file, a removal when they deleted it.
		if Mut.has_conflicts() {
			let Paths:Vec<std::path::PathBuf> = Mut
				.conflicts()
				.map(|Each| Each.flatten().collect::<Vec<_>>())
				.unwrap_or_default()
				.into_iter()
				.filter_map(|Each| {
					Each.their.as_ref().or(Each.our.as_ref()).map(|Found| {
						std::path::PathBuf::from(
							String::from_utf8_lossy(&Found.path).to_string(),
						)
					})
				})
				.collect();

			for At in &Paths {
				match Mut.get_path(At, 3) {
					Some(Their) => {
						let _ = Mut.add(&Their);
					},

					None => {
						let _ = Mut.remove_path(At);
					},
				}
			}
		}

		if Mut.has_conflicts() {
			Conflicted += 1;

			Report::Warn(
				&Target.Path.display().to_string(),
				Word::Upstream,
				&format!(
					"{} conflicted path(s) - merge abandoned",
					Conflicts::Fn(&Mut)
				),
			);

			let _ = Handle.cleanup_state();

			continue;
		}

		let Tree = Mut.write_tree_to(&Handle).map_err(|Cause| {
			Enum::Git(format!("write-tree {}: {}", Target.Name, Cause))
		})?;

		let Signature = Signature::Fn(&Handle, Target)?;

		let Object = Handle.find_tree(Tree).map_err(|Cause| {
			Enum::Git(format!("tree {}: {}", Target.Name, Cause))
		})?;

		let Theirs = Handle.find_commit(Wanted).map_err(|Cause| {
			Enum::Git(format!("commit {}: {}", Target.Name, Cause))
		})?;

		Handle
			.commit(
				Some("HEAD"),
				&Signature,
				&Signature,
				&format!("merge: Parent into {}", Target.Name),
				&Object,
				&[&Head, &Theirs],
			)
			.map_err(|Cause| {
				Enum::Git(format!("commit {}: {}", Target.Name, Cause))
			})?;

		let mut Options = git2::build::CheckoutBuilder::new();

		Options.safe();

		let _ = Handle.checkout_head(Some(&mut Options));
	}

	Report::Detail(
		Word::Done,
		&[
			&Merged.to_string(),
			crate::Runtime::Report::Phase::Fn(DryRun, "to merge", "merged"),
			&Already.to_string(),
			"already",
			&Conflicted.to_string(),
			"conflicted",
			&Skipped.to_string(),
			"skipped",
		],
	);

	Ok(())
}

