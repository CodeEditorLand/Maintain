//! # Repository::Reset::Track: point the branch at its fork upstream
//!
//! ## What this is
//!
//! The upstream write that makes `Name` track `Source/Name` after a reset.
//!
//! ## Why it exists
//!
//! A reset moves the local branch onto the parent tip; the branch it is
//! published as is the fork's. Naming that upstream is what lets a later
//! `git pull` read the copy the tree actually consumes.
//!
//! ## What it refuses
//!
//! - A branch that does not exist locally: returns, because there is no branch
//!   to point at an upstream.
//! - A refused upstream write: reported, not fatal.
//!
//! Implementation detail: `Fn` is the only function here.

use ::Report::Word;

use crate::Runtime::Report;

/// Point `Name` at the fork branch it is now published as.
pub fn Fn(Handle:&git2::Repository, Name:&str) {
	let mut Found = match Handle.find_branch(Name, git2::BranchType::Local) {
		Ok(Found) => Found,

		Err(_) => return,
	};

	let Upstream = format!("Source/{}", Name);

	match Found.set_upstream(Some(&Upstream)) {
		Ok(()) => Report::Detail(Word::Upstream, &[Name, "tracks", &Upstream]),

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				&format!("track {}: {}", Upstream, Cause),
			)
		},
	}
}
