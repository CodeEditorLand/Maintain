//! # Release::Note: the changelog entries one range of history holds
//!
//! ## Contract
//!
//! - `Fn(LandRoot, From, To) -> Type<Vec<String>>`: walks commits reachable
//!   from `To` and not from `From`, newest first, one `"<short> <summary>"`
//!   line per commit, capped at `Cap` commits with a final `"... <N> more
//!   commits"` entry.
//! - `MUST` resolve `From` and `To` as commits (mechanism: `Resolve`).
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
//! Implementation detail: `Cap` is the length the list stops at, and
//! `Resolve` and `Short` are used by `Fn` alone.

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};

/// How many commits one changelog lists before it says the rest exist.
const Cap:usize = 100;

/// The changelog entries between two revisions, newest first.
///
/// # Errors
///
/// Returns `Enum::Git` when the repository cannot be opened, a revision cannot
/// be resolved, the revwalk fails, or a commit cannot be read.
pub fn Fn(LandRoot:&Path, From:Option<&str>, To:&str) -> Type<Vec<String>> {

	let Handle = git2::Repository::open(LandRoot).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", LandRoot.display(), Cause))
	})?;

	let Tip = Resolve(&Handle, To)?;

	let mut Walk = Handle.revwalk().map_err(|Cause| {
		Enum::Git(format!("revwalk {}: {}", LandRoot.display(), Cause))
	})?;

	Walk.push(Tip)
		.map_err(|Cause| Enum::Git(format!("push {}: {}", To, Cause)))?;

	match From {
		Some(From) => {
			let Stop = Resolve(&Handle, From)?;

			Walk.hide(Stop).map_err(|Cause| {
				Enum::Git(format!("hide {}: {}", From, Cause))
			})?;
		},

		None => {},
	}

	let mut Found:Vec<String> = Vec::new();

	let mut Rest = 0usize;

	for Each in Walk {
		let Oid = M!(Take_Ok(
			Each,

			Oid,

			Cause,

			return Err(Enum::Git(format!("walk: {}", Cause)))
		));

		if Found.len() >= Cap {
			Rest += 1;

			continue;
		}

		let Commit = Handle
			.find_commit(Oid)
			.map_err(|Cause| Enum::Git(format!("commit {}: {}", Oid, Cause)))?;

		let Summary = Commit.summary().ok().flatten().unwrap_or("(no summary)");

		Found.push(format!("{} {}", Short(&Oid), Summary));
	}

	if Rest > 0 {
		Found.push(format!("... {} more commits", Rest));
	}

	Ok(Found)
}

/// The commit one revision names.
fn Resolve(Handle:&git2::Repository, Rev:&str) -> Type<git2::Oid> {

	let Object = Handle
		.revparse_single(Rev)
		.map_err(|Cause| Enum::Git(format!("{}: {}", Rev, Cause)))?;

	let Commit = Object
		.peel_to_commit()
		.map_err(|Cause| Enum::Git(format!("{}: {}", Rev, Cause)))?;

	Ok(Commit.id())
}

/// The first seven characters of one object id.
fn Short(Oid:&git2::Oid) -> String {

	let Text = Oid.to_string();

	match Text.get(..7) {
		Some(Short) => Short.to_string(),

		None => Text,
	}
}
