//! # Transfer::Repo: move a repository between GitHub organisations
//!
//! ## What this is
//!
//! One repository move: check that the source exists, that the destination
//! does not already hold the name, then ask the GitHub API to transfer it.
//!
//! ## Why it exists
//!
//! A transfer is not a copy: the repository keeps its history, issues and
//! forks, and the old location becomes a redirect. It is also not
//! idempotent - a second call fails once the first has moved the name - so
//! the three checks are the operation: missing source, already transferred,
//! and the move itself. Doing them by hand is how a half-moved organisation
//! happens.
//!
//! `gh` is the program, because it already holds the caller's credentials.
//! `--DryRun` prints the exact `gh api` call and moves nothing.
//!
//! ## What it refuses
//!
//! - A move without a destination organisation: refused before any call.
//! - A missing source: reported and skipped, not attempted.
//! - A name the destination already holds: reported and skipped, because the
//!   API would refuse it and the reason would be lost.
//! - A silent write: the move is printed only when it is performed.
//!
//! Implementation detail: `View` and `Plan` are the operation's own, used
//! only by `Fn`.

use std::path::Path;

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
};

/// Move every named repository from `SourceOrg` to `DestinationOrg`.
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

	println!("transfer\t{}\t{}", SourceOrg, DestinationOrg);

	let mut Moved = 0usize;

	let mut Skipped = 0usize;

	let mut Missing = 0usize;

	for Repo in Repos {
		let Source = format!("{}/{}", SourceOrg, Repo);

		let Destination = format!("{}/{}", DestinationOrg, Repo);

		match View(LandRoot, &Source) {
			true => {},

			false => {
				println!("  missing\t{}", Source);

				Missing += 1;

				continue;
			},
		}

		match View(LandRoot, &Destination) {
			true => {
				println!("  skip\t{}\talready in {}", Repo, DestinationOrg);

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
				println!("  moved\t{}", Repo);

				Moved += 1;
			},

			Code => {
				println!(
					"  fail\t{}\texited {}\t{}",
					Repo,
					Code,
					Done.Stderr.trim()
				);
			},
		}
	}

	println!(
		"  done\tmoved\t{}\tskipped\t{}\tmissing\t{}",
		Moved, Skipped, Missing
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
	println!(
		"  plan\tgh api --method POST repos/{}/transfer -f new_owner={}",
		Source, DestinationOrg
	);
}
