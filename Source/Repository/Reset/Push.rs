//! # Repository::Reset::Push: force the branch onto `Source`
//!
//! ## What this is
//!
//! The force-push that makes the fork's branch match the local branch a
//! reset just moved onto the parent tip.
//!
//! ## Why it exists
//!
//! `Current` is a byte-exact copy of the parent, so the published branch is
//! force-pushed rather than merged. A refusal is reported, because one
//! repository's fork must not end the reset of the tree.
//!
//! ## What it refuses
//!
//! - A repository with no `Source`: reported, not fatal.
//! - A refused push: reported, not fatal.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Runtime::Report::{self, Word};

/// Force the branch onto `Source`, reporting a refusal rather than failing.
pub fn Fn(Handle:&git2::Repository, Name:&str) {
	let RefSpec = format!("+refs/heads/{0}:refs/heads/{0}", Name);

	match Handle.find_remote("Source") {
		Ok(mut Each) => {
			let mut Options = git2::PushOptions::new();

			Options.remote_callbacks(crate::Repository::Credentials::Fn());

			match Each.push(&[&RefSpec], Some(&mut Options)) {
				Ok(()) => {},

				Err(Cause) => {
					Report::Warn(
						&Handle.path().display().to_string(),
						Word::Upstream,
						&format!("push {}: {}", Name, Cause),
					);
				},
			}
		},

		Err(_) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				"no Source remote",
			);
		},
	}
}
