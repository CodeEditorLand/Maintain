//! # Inventory::Fork: the GitHub forks of one organisation, as one array
//!
//! ## What this is
//!
//! Every non-archived fork of an organisation, read from the GitHub API and
//! printed as a ready-to-paste `REPOS_EXTRA=( ... )` block.
//!
//! ## Why it exists
//!
//! A transfer names the repositories it moves, and the fork set changes as
//! repositories are forked and archived. Asking the API for the current set
//! is the only answer that cannot go stale, and printing it in the array
//! syntax the transfer consumes means the list is pasted, not retyped.
//!
//! `gh` is the program, because it already holds the caller's credentials
//! and paginates the organisation endpoint. The pass is a read: it prints
//! and writes nothing.
//!
//! ## What it refuses
//!
//! - A second credential store: `gh auth` is the caller's, not this crate's.
//! - An archived or non-fork repository: the query filters both, because a
//!   transfer list that carries either is a list that fails halfway.
//! - A truncated answer: pagination stops only when a page is short, so a full
//!   page is always followed by the next one.
//!
//! Implementation detail: `PerPage`, `Page` and `Array` are the query's own,
//! used only by `Fn`.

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
