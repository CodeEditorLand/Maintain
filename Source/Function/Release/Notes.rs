//=============================================================================//
// File Path: Element/Maintain/Source/Function/Release/Notes.rs
//=============================================================================//
// Module: Notes
//
// Brief Description: The changelog entries one range of history holds.
//
// WHY THIS EXISTS:
// ================
//
// A release note is the list of commits since the last release, and the
// only honest source of it is the repository itself. Reading the log
// through libgit2 means the entries are the same on every machine, with no
// dependence on a `git log` format string or on the text of a subprocess.
//
// WHAT IT REFUSES:
// ================
//
// - A tag lookup: the range is the two revisions the caller named, so the
//   note cannot silently describe a different range than the one asked for.
// - An unbounded list: a range with no start is capped, and the cap is
//   printed as its own entry instead of being applied in silence.
// - A body: one line per commit, because a changelog is a list of changes.
//=============================================================================//

use std::path::Path;

use crate::Interface::Error::{Error, Result};

/// How many commits one changelog lists before it says the rest exist.
const Cap:usize = 100;

/// The changelog entries between two revisions, newest first.
pub fn Fn(
	LandRoot:&Path,
	From:Option<&str>,
	To:&str,
) -> Result<Vec<String>> {
	let Handle = git2::Repository::open(LandRoot).map_err(|Cause| {
		Error::Git(format!("open {}: {}", LandRoot.display(), Cause))
	})?;

	let Tip = Resolve(&Handle, To)?;

	let mut Walk = Handle.revwalk().map_err(|Cause| {
		Error::Git(format!("revwalk {}: {}", LandRoot.display(), Cause))
	})?;

	Walk.push(Tip).map_err(|Cause| {
		Error::Git(format!("push {}: {}", To, Cause))
	})?;

	match From {
		Some(From) => {
			let Stop = Resolve(&Handle, From)?;

			Walk.hide(Stop).map_err(|Cause| {
				Error::Git(format!("hide {}: {}", From, Cause))
			})?;
		}

		None => {}
	}

	let mut Found:Vec<String> = Vec::new();
	let mut Rest = 0usize;

	for Each in Walk {
		let Oid = match Each {
			Ok(Oid) => Oid,

			Err(Cause) => {
				return Err(Error::Git(format!("walk: {}", Cause)))
			}
		};

		if Found.len() >= Cap {
			Rest += 1;

			continue;
		}

		let Commit = Handle.find_commit(Oid).map_err(|Cause| {
			Error::Git(format!("commit {}: {}", Oid, Cause))
		})?;

		let Summary = Commit.summary().unwrap_or("(no summary)");

		Found.push(format!("{} {}", Short(&Oid), Summary));
	}

	if Rest > 0 {
		Found.push(format!("... {} more commits", Rest));
	}

	Ok(Found)
}

/// The commit one revision names.
fn Resolve(Handle:&git2::Repository, Rev:&str) -> Result<git2::Oid> {
	let Object = Handle.revparse_single(Rev).map_err(|Cause| {
		Error::Git(format!("{}: {}", Rev, Cause))
	})?;

	let Commit = Object.peel_to_commit().map_err(|Cause| {
		Error::Git(format!("{}: {}", Rev, Cause))
	})?;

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
