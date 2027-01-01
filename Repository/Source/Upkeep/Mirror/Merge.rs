//! # Repository::Upkeep::Mirror::Merge: bring the parent's branch into ours
//!
//! ## Contract
//!
//! - `Fn(Root: &Path, Whole: bool, DryRun: bool) -> Type<()>`: fetch `Parent`
//!   and merge its branch tip into `HEAD`, resolving conflicts to the parent's
//!   side (`-X theirs`), then commit.
//! - `MUST NOT` fetch or commit when `DryRun` is true (mechanism: `if !DryRun`
//!   and `if DryRun` early `continue`).
//! - `MUST` count a tip already reachable from `HEAD` as already merged and
//!   write no commit (mechanism: `if Head.id() == Wanted ||
//!   graph_descendant_of`).
//! - Refuses a merge that still has conflicted paths after resolving to stage
//!   3: reports the count, calls `cleanup_state`, and leaves the repository
//!   uncommitted (mechanism: `if Mut.has_conflicts()`).
//! - Refuses a fetch failure or unresolvable `Parent/HEAD` by skipping that
//!   repository, warning when a fetch or `Parent/HEAD` lookup fails (mechanism:
//!   `match` and `Option` checks).
//! - Refuses a signature, index, tree or commit failure as `Enum::Git`
//!   (mechanism: `Result` via `map_err` and `?`).
//!
//! ## Limits
//!
//! - Does not continue the pass after a signature, index, tree or commit error;
//!   those return `Err` and stop remaining repositories.
//! - Does not report an absent `Parent` remote per repository; it only
//!   increments the skipped count.
//! - Does not preserve "our" side on a conflicting hunk; stage 3 (theirs) is
//!   chosen, and a path with no stage 3 is removed.

pub mod Conflict;

pub mod Parent;

pub mod Signature;

/// Merge every repository's parent branch into its current one.
///
/// # Errors
///
/// Returns `Enum::Git` when the repository scope cannot be resolved or when a
/// signature, index, tree or commit operation fails.
pub fn Fn(Root: &Path, Whole: bool, DryRun: bool) -> ErrorResultType<()> {
	let Tree = crate::Read::Locate::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Upstream, &["merge"]);

	let mut Merged = 0usize;

	let mut Already = 0usize;

	let mut Conflicted = 0usize;

	let mut Skipped = 0usize;

	for Target in &Tree {
		let Handle = M!(Take_Ok_Or(
			crate::Read::Locate::Handle::Fn(Target),
			Found,
			_,
			continue
		));

		if Handle.find_remote("Parent").is_err() {
			Skipped += 1;

			continue;
		}

		if !DryRun {
			match crate::RemoteAccess::Access::Remote::Fetch::Fn(
				&Handle,
				"Parent",
				&[],
				git2::AutotagOption::None,
			) {
				Ok(()) => {},

				Err(Cause) => {
					Report::Warn(
						&Target.Path.display().to_string(),
						Word::Upstream,
						&Cause,
					);

					continue;
				},
			}
		}

		let Wanted = M!(Let_Some(Parent::Fn(&Handle), Wanted, {
			Skipped += 1;

			Report::Warn(
				&Target.Path.display().to_string(),
				Word::Upstream,
				"Parent/HEAD could not be resolved",
			);

			continue;
		}));

		let Head =
			Handle.head().ok().and_then(|Each| Each.peel_to_commit().ok());

		let Head = M!(Let_Some(Head, Head, {
			Skipped += 1;

			continue;
		}));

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
					&crate::Read::Walk::Short::Fn(Wanted),
					&crate::Read::Walk::Short::Fn(Head.id())
				),
				::Runtime::Report::Phase::Fn(DryRun, "would merge", "merged"),
			],
		);

		if DryRun {
			continue;
		}

		let Annotated =
			Handle.find_annotated_commit(Wanted).map_err(|Cause| {
				RuntimeErrorEnum::Git(format!(
					"annotate {}: {}",
					Target.Name, Cause
				))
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
			RuntimeErrorEnum::Git(format!("index {}: {}", Target.Name, Cause))
		})?;

		// `-X theirs`: libgit2 exposes no merge file favour in this binding,
		// so every conflicted path is resolved to the incoming stage itself -
		// their blob when they kept the file, a removal when they deleted it.
		if Mut.has_conflicts() {
			let Paths: Vec<std::path::PathBuf> = M!(Mut
				.conflicts()
				.map(|Each| Each.flatten().collect::<Vec<_>>())
				|> Default)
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
					Conflict::Fn(&Mut)
				),
			);

			let _ = Handle.cleanup_state();

			continue;
		}

		let Tree = Mut.write_tree_to(&Handle).map_err(|Cause| {
			RuntimeErrorEnum::Git(format!(
				"write-tree {}: {}",
				Target.Name, Cause
			))
		})?;

		let Signature = Signature::Fn(&Handle, Target)?;

		let Object = Handle.find_tree(Tree).map_err(|Cause| {
			RuntimeErrorEnum::Git(format!("tree {}: {}", Target.Name, Cause))
		})?;

		let Theirs = Handle.find_commit(Wanted).map_err(|Cause| {
			RuntimeErrorEnum::Git(format!("commit {}: {}", Target.Name, Cause))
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
				RuntimeErrorEnum::Git(format!(
					"commit {}: {}",
					Target.Name, Cause
				))
			})?;

		let mut Options = git2::build::CheckoutBuilder::new();

		Options.safe();

		let _ = Handle.checkout_head(Some(&mut Options));
	}

	Report::Detail(
		Word::Done,
		&[
			&Merged.to_string(),
			::Runtime::Report::Phase::Fn(DryRun, "to merge", "merged"),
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

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Report;
