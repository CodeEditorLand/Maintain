//! # Inventory::Fork: the GitHub forks of one organisation, as one array
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Org, DryRun) -> Type<()>`: with `DryRun`, prints the org and
//!   page size and returns; otherwise pages `gh api
//!   orgs/{Org}/repos?type=forks` and prints a `REPOS_EXTRA=( ... )` array of
//!   live forks.
//! - `MUST` filter to `fork == true` and `archived == false` through the jq
//!   `Query::Const`.
//! - `MUST` stop paging only on an empty or short page; a full page always
//!   requests the next page.
//! - Refuses a non-zero `gh` exit (mechanism: `Result` returns `Enum::Command`)
//!   and a command that cannot run (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Depends on `gh` being installed and authenticated as the caller; it stores
//!   no credentials.
//! - Does not write files; the array is printed for pasting into the transfer
//!   scripts.
//! - `DryRun` does not query GitHub; it prints only the page size.
//!
//! Implementation detail: `PerPage::Const`, `Query::Const` and `Array::Fn` are
//! used by `Fn` alone.

mod PerPage;

mod Query;

mod Array;

/// Print every live fork of `Org` as a `REPOS_EXTRA` array.
///
/// # Errors
///
/// Returns `Enum::Command` when `gh api` exits non-zero, and the command error
/// when `gh` cannot be started.
pub fn Fn(LandRoot:&Path, Org:&str, DryRun:bool) -> ErrorResultType<()> {

	if DryRun {
		println!(
			"  fork\t{}\tper_page\t{}",

			Org,

			crate::Inventory::Fork::PerPage::Const
		);

		return Ok(());
	}

	let mut All:Vec<String> = Vec::new();

	let mut Page = 1usize;

	loop {
		let Path = format!(
			"orgs/{}/repos?type=forks&per_page={}&page={}",

			Org,

			crate::Inventory::Fork::PerPage::Const,

			Page
		);

		let Done = Command::Run::Fn(
			"gh",

			&[
				"api",

				"--paginate=false",

				&Path,

				"--jq",

				crate::Inventory::Fork::Query::Const,
			],

			LandRoot,
		)?;

		match Done.Code {
			0 => {},

			Code => {
				return Err(RuntimeErrorEnum::Command(format!(
					"gh api exited {}: {}",

					Code,

					Done.Stderr.trim()
				)));
			},
		}

		let Batch:Vec<String> = Done
			.Stdout
			.lines()
			.filter(|Line| !Line.trim().is_empty())
			.map(|Line| Line.trim().to_string())
			.collect();

		if Batch.is_empty() {
			break;
		}

		let Count = Batch.len();

		All.extend(Batch);

		match Count < crate::Inventory::Fork::PerPage::Const {
			true => break,

			false => Page += 1,
		}
	}

	crate::Inventory::Fork::Array::Fn(Org, &All);

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};

use ::Runtime::Command;
