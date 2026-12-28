//! # Repository::Upkeep::Mirror::Rebase: every `Integration` replayed onto its `Current`
//!
//! ## Contract
//!
//! - `Fn(Root: &Path, Whole: bool, DryRun: bool) -> Type<()>`: for every
//!   repository in scope with an `Integration` branch, fast-forward it to
//!   `Current` when it has no own commits, replay its commits onto `Current`
//!   otherwise, and leave it alone when `Current` is already contained.
//! - `MUST NOT` write `Current`; only `Integration` is moved (mechanism: only
//!   `refs/heads/Integration` is updated).
//! - `MUST NOT` move `Integration` when the replay conflicts (mechanism:
//!   `Result` returned before `Move`).
//! - `MUST NOT` move a checked-out `Integration` over a modified work tree
//!   (mechanism: `Dirty` check in `Move` returning `Err` before the reference
//!   update).
//! - `MUST NOT` move any reference when `DryRun` is true (mechanism: early
//!   `continue` before `Move`/`Replay`).
//! - Refuses a failed move or replay per repository by warning and counting it
//!   failed (mechanism: `match` on `Move`/`Replay`).
//!
//! ## Limits
//!
//! - Does not clean up commits written during a replay that later fails; only
//!   the reference stays unchanged.
//! - Does not treat an untracked path as dirty for a checkout.
//! - Does not report a repository that cannot be opened; it is skipped
//!   silently.
//!
//! Implementation detail: `Mirror`, `Patch`, `Distance`, `Measure`, `Tip`,
//! `Here`, `Move`, `Replay`, `Walk`, `Empty`, `Dirty` and `Conflicts` are used
//! by `Fn` alone.

pub mod Branch;

pub mod Check;

pub mod Model;

pub mod Resolve;

pub mod Rewrite;

/// Bring every `Integration` up to its `Current`, and never touch `Current`.
///
/// # Errors
///
/// Returns an error when the repository scope cannot be resolved.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {

	let Tree = crate::Repository::Read::Locate::Scope::Fn(Root, Whole)?;

	Report::Line(
		Word::Branch,

		&[
			crate::Repository::Upkeep::Mirror::Rebase::Branch::Patch::Const,

			"onto",

			crate::Repository::Upkeep::Mirror::Rebase::Branch::Mirror::Const,
		],
	);

	let mut Moved = 0usize;

	let mut Replayed = 0usize;

	let mut Already = 0usize;

	let mut Skipped = 0usize;

	let mut Missing = 0usize;

	let mut Failed = 0usize;

	for Each in &Tree {
		let Handle = M!(Take_Ok_Or(
			git2::Repository::open(&Each.Path),

			Found,

			_,

			continue
		));

		if Handle
			.find_branch(
				crate::Repository::Upkeep::Mirror::Rebase::Branch::Patch::Const,

				git2::BranchType::Local,
			)
			.is_err()

		{
			Skipped += 1;

			continue;
		}

		let Distance = M!(Let_Some(
			crate::Repository::Upkeep::Mirror::Rebase::Resolve::Measure::Fn(
				&Handle
			),

			Distance,

			{
				Missing += 1;

				Report::Warn(
				&Each.Path.display().to_string(),

				Word::Branch,

				&format!("no {} branch to bring it up to", crate::Repository::Upkeep::Mirror::Rebase::Branch::Mirror::Const),
			);

				continue;
			}
		));

		if Distance.Behind == 0 {
			Already += 1;

			continue;
		}

		// Nothing of ours to replay: the branch is a strict ancestor of the
		// mirror, so the repair is a move and not a rewrite.
		if Distance.Ahead == 0 {
			Moved += 1;

			Report::Detail(
				Word::Branch,

				&[
					&Each.Name,

					crate::Repository::Upkeep::Mirror::Rebase::Branch::Patch::Const,

					&format!("fast-forward {} commit(s)", Distance.Behind),

					crate::Runtime::Report::Phase::Fn(
						DryRun, "planned", "done",
					),
				],
			);

			if DryRun {
				continue;
			}

			match crate::Repository::Upkeep::Mirror::Rebase::Rewrite::Move::Fn(
				&Handle,

				Each,

				Distance.Onto,
			) {
				Ok(()) => {},

				Err(Why) => {
					Failed += 1;

					Report::Warn(
						&Each.Path.display().to_string(),

						Word::Branch,

						&Why,
					);
				},
			}

			continue;
		}

		Replayed += 1;

		Report::Detail(
			Word::Branch,

			&[
				&Each.Name,

				crate::Repository::Upkeep::Mirror::Rebase::Branch::Patch::Const,

				&format!("replay {} commit(s) onto {}", Distance.Ahead, crate::Repository::Upkeep::Mirror::Rebase::Branch::Mirror::Const),

				crate::Runtime::Report::Phase::Fn(DryRun, "planned", "done"),
			],
		);

		if DryRun {
			continue;
		}

		match crate::Repository::Upkeep::Mirror::Rebase::Rewrite::Replay::Fn(
			&Handle,

			Each,

			Distance.From,

			Distance.Onto,
		) {
			Ok(()) => {},

			Err(Why) => {
				Failed += 1;

				Report::Warn(
					&Each.Path.display().to_string(),

					Word::Branch,

					&Why,
				);
			},
		}
	}

	Report::Detail(
		Word::Done,

		&[
			&Moved.to_string(),

			crate::Runtime::Report::Phase::Fn(
				DryRun,

				"to fast-forward",

				"fast-forwarded",
			),

			&Replayed.to_string(),

			crate::Runtime::Report::Phase::Fn(DryRun, "to replay", "replayed"),

			&Already.to_string(),

			"already",

			&Skipped.to_string(),

			"no integration",

			&Missing.to_string(),

			"no current",

			&Failed.to_string(),

			"failed",
		],
	);

	Ok(())
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::{Error::Result::Type, Report};
