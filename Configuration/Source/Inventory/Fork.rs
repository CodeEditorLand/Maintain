//! # Inventory::Fork: the GitHub forks of one organisation, as one array
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Org, DryRun) -> Type<()>`: with `DryRun`, prints the org and
//!   page size and returns; otherwise pages `gh api
//!   orgs/{Org}/repos?type=forks` and prints a `REPOS_EXTRA=( ... )` array of
//!   live forks.
//! - `MUST` filter to `fork == true` and `archived == false` through the jq
//!   `Query`.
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
//! Implementation detail: `PerPage`, `Query` and `Array` are used by `Fn`
//! alone.

use std::path::Path;

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
};

/// How many repositories one page holds.
const PerPage:usize = 100;

/// The query the API answers, filtered to live forks.
const Query:&str = ".[] | select(.fork == true and .archived == false) | .name";

/// Print every live fork of `Org` as a `REPOS_EXTRA` array.
///
/// # Errors
///
/// Returns `Enum::Command` when `gh api` exits non-zero, and the command error
/// when `gh` cannot be started.
pub fn Fn(LandRoot:&Path, Org:&str, DryRun:bool) -> Type<()> {

	if DryRun {
		println!("  fork\t{}\tper_page\t{}", Org, PerPage);

		return Ok(());
	}

	let mut All:Vec<String> = Vec::new();

	let mut Page = 1usize;

	loop {
		let Path = format!(
			"orgs/{}/repos?type=forks&per_page={}&page={}",

			Org, PerPage, Page
		);

		let Done = Command::Run::Fn(
			"gh",

			&["api", "--paginate=false", &Path, "--jq", Query],

			LandRoot,
		)?;

		match Done.Code {
			0 => {},

			Code => {
				return Err(Enum::Command(format!(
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

		match Count < PerPage {
			true => break,

			false => Page += 1,
		}
	}

	Array(Org, &All);

	Ok(())
}

/// Print the array the transfer scripts paste.
fn Array(Org:&str, All:&[String]) {

	println!("# ── {} forks ──", Org);

	println!("REPOS_EXTRA=(");

	for Name in All {
		println!("    {}", Name);
	}

	println!(")");

	println!("  forks\t{}", All.len());
}
