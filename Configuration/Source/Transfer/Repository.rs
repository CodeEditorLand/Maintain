//! # Transfer::Repository: move a repository between GitHub organisations
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <SourceOrg>, <DestinationOrg>, <Repos>, <DryRun>) ->
//!   Type<()>`: checks each repository with `gh repo view`, then posts
//!   `repos/<Source>/transfer` with `new_owner=<DestinationOrg>` unless
//!   `DryRun`.
//! - `MUST` refuse an empty destination organisation before any call
//!   (mechanism: `Result` returning `Enum::Refused`).
//! - `MUST` report a missing source or an already-held destination name and
//!   skip that repository (mechanism: `match` on `View`).
//! - `MUST NOT` move anything when `DryRun` is true: only the `gh api` call is
//!   printed (mechanism: `match` on `DryRun`).
//! - `MUST` send the move through `Runtime::Command::Run::Fn` (mechanism:
//!   single call site).
//!
//! ## Limits
//!
//! - Does not fail the verb on a non-zero `gh` exit; the failure is reported in
//!   the summary and the loop continues.
//! - Does not guarantee the move is repeatable; a second call after a
//!   successful transfer sees the destination name taken.
//! - Does not verify the transfer after the API call returns success.
//!
//! Implementation detail: `View` and `Plan` are the operation's own, used
//! only by `Fn`.

use std::path::Path;

use Evidential::Word;

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
	Report,
};

/// Move every named repository from `SourceOrg` to `DestinationOrg`.
///
/// # Errors
///
/// Returns `Err` when `DestinationOrg` is empty or when the `gh` process
/// cannot be started; a non-zero exit is reported, not returned.
pub fn Fn(
	LandRoot:&Path,

	SourceOrg:&str,

	DestinationOrg:&str,

	Repos:&[String],

	DryRun:bool,
) -> Type<()> {

	if DestinationOrg.is_empty() {
		return Err(Enum::Refused(
			"transfer: --DestinationOrg is required".to_string(),
		));
	}

	Report::Line(Word::Transfer, &[SourceOrg, DestinationOrg]);

	let mut Moved = 0usize;

	let mut Skipped = 0usize;

	let mut Missing = 0usize;

	for Repository in Repos {
		let Source = format!("{}/{}", SourceOrg, Repository);

		let Destination = format!("{}/{}", DestinationOrg, Repository);

		match View(LandRoot, &Source) {
			true => {},

			false => {
				Report::Detail(Word::Missing, &[&Source]);

				Missing += 1;

				continue;
			},
		}

		match View(LandRoot, &Destination) {
			true => {
				Report::Detail(
					Word::Skip,

					&[Repository, &format!("already in {}", DestinationOrg)],
				);

				Skipped += 1;

				continue;
			},

			false => {},
		}

		if DryRun {
			Plan(&Source, DestinationOrg);

			continue;
		}

		let Done = Command::Run::Fn(
			"gh",

			&[
				"api",

				"--method",

				"POST",

				&format!("repos/{}/transfer", Source),

				"-f",

				&format!("new_owner={}", DestinationOrg),
			],

			LandRoot,
		)?;

		match Done.Code {
			0 => {
				Report::Detail(Word::Moved, &[Repository]);

				Moved += 1;
			},

			Code => {
				Report::Detail(
					Word::Fail,

					&[
						Repository,

						&format!("exited {}", Code),

						Done.Stderr.trim(),
					],
				);
			},
		}
	}

	Report::Detail(
		Word::Done,

		&[
			"moved",

			&Moved.to_string(),

			"skipped",

			&Skipped.to_string(),

			"missing",

			&Missing.to_string(),
		],
	);

	Ok(())
}

/// Whether `Full` names a repository the caller can see.
fn View(Cwd:&Path, Full:&str) -> bool {

	match Command::Run::Fn("gh", &["repo", "view", Full], Cwd) {
		Ok(Done) => Done.Code == 0,

		Err(_) => false,
	}
}

/// Print the call a dry run would make.
fn Plan(Source:&str, DestinationOrg:&str) {

	Report::Detail(
		Word::Plan,

		&[&format!(
			"gh api --method POST repos/{}/transfer -f new_owner={}",

			Source, DestinationOrg
		)],
	);
}
