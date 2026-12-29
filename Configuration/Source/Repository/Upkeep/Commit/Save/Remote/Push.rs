//! # Repository::Upkeep::Commit::Save::Remote::Push: Push the current branch to its upstream branch, reporting a refusal.
//!
//! ## Contract
//!
//! - `Fn(Handle, Remote, Branch) -> bool`: push the current branch to `Branch`
//!   on `Remote`, reporting the outcome; returns whether the push succeeded.

/// Push the current branch to its upstream branch, reporting a refusal.
///
/// Returns whether the push succeeded.
pub(crate) fn Fn(Handle:&git2::Repository, Remote:&str, Branch:&str) -> bool {
	let RefSpec = format!(
		"refs/heads/{}:refs/heads/{}",
		crate::Repository::Read::Locate::Current::Fn(Handle)
			.unwrap_or_else(|| "HEAD".to_string()),
		Branch
	);

	match crate::Repository::RemoteAccess::Access::Remote::Push::Fn(
		Handle, Remote, &RefSpec,
	) {
		Ok(()) => {
			Report::Detail(Word::Upstream, &[Remote, Branch, "pushed"]);

			true
		},

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				&Cause,
			);

			false
		},
	}
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;
