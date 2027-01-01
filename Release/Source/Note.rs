//! # Release::Note: the changelog entries one range of history holds
//!
//! ## Contract
//!
//! - `Fn(LandRoot, From, To) -> Type<Vec<String>>`: walks commits reachable
//!   from `To` and not from `From`, newest first, one `"<short> <summary>"`
//!   line per commit, capped at `Cap::Const` commits with a final `"... <N>
//!   more commits"` entry.
//! - `MUST` resolve `From` and `To` as commits (mechanism: `Resolve::Fn`).
//! - `MUST NOT` look up a tag or include commit bodies; the range is the
//!   caller's and each entry is one line (mechanism: `revwalk` range).
//! - Refuses a repository that cannot be opened, a revision that cannot be
//!   resolved, a revwalk failure, and a commit that cannot be read (mechanism:
//!   `Enum::Git`).
//!
//! ## Limits
//!
//! - Does not choose the range; `From` and `To` come from the caller.
//! - Does not include full object IDs (first seven characters only) or commit
//!   bodies.
//!
//! Because: libgit2 keeps the entries the same on every machine, with no
//! dependence on a `git log` format string or subprocess text.
//!
//! Implementation detail: `Cap::Const` is the length the list stops at, and
//! `Resolve::Fn` and `Short::Fn` are used by `Fn` alone.

pub mod Cap;

pub mod Resolve;

pub mod Short;

/// The changelog entries between two revisions, newest first.
///
/// # Errors
///
/// Returns `Enum::Git` when the repository cannot be opened, a revision cannot
/// be resolved, the revwalk fails, or a commit cannot be read.
pub fn Fn(
	LandRoot: &Path,

	From: Option<&str>,

	To: &str,
) -> ErrorResultType<Vec<String>> {

	let Handle = git2::Repository::open(LandRoot).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!("open {}: {}", LandRoot.display(), Cause))
	})?;

	let Tip = Resolve::Fn(&Handle, To)?;

	let mut Walk = Handle.revwalk().map_err(|Cause| {
		RuntimeErrorEnum::Git(format!(
			"revwalk {}: {}",

			LandRoot.display(),

			Cause
		))
	})?;

	Walk.push(Tip).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!("push {}: {}", To, Cause))
	})?;

	match From {
		Some(From) => {
			Walk.hide(Resolve::Fn(&Handle, From)?).map_err(|Cause| {
				RuntimeErrorEnum::Git(format!("hide {}: {}", From, Cause))
			})?;
		},

		None => {},
	}

	let mut Found: Vec<String> = Vec::new();

	let mut Rest = 0usize;

	for Each in Walk {
		let Oid = M!(Take_Ok(
			Each,

			Oid,

			Cause,

			return Err(RuntimeErrorEnum::Git(format!("walk: {}", Cause)))
		));

		if Found.len() >= Cap::Const {
			Rest += 1;

			continue;
		}

		let Commit = Handle.find_commit(Oid).map_err(|Cause| {
			RuntimeErrorEnum::Git(format!("commit {}: {}", Oid, Cause))
		})?;

		Found.push(format!(
			"{} {}",

			Short::Fn(&Oid),

			Commit.summary().ok().flatten().unwrap_or("(no summary)")
		));
	}

	if Rest > 0 {
		Found.push(format!("... {} more commits", Rest));
	}

	Ok(Found)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
