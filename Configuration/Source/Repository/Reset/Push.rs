//! # Repository::Reset::Push: force the branch onto `Source`
//!
//! ## Contract
//!
//! - `Fn(Handle:&git2::Repository, Name:&str)`: force-push `Name` to `Source`
//!   with the refspec `+refs/heads/<Name>:refs/heads/<Name>`.
//! - `MUST NOT` return an error; a refused push is reported as a warning
//!   (mechanism: `match` on `Result` -> `Report::Warn`).
//!
//! ## Limits
//!
//! - Does not check that `Source` exists before pushing; a missing remote is
//!   warned like any other refusal.
//! - Does not use a lease; the push is forced unconditionally.
//!
//! Because: `Current` is a byte-exact copy of the parent, so the published
//! branch is force-pushed rather than merged, and one repository's fork must
//! not end the reset of the tree.

use Evidential::Word;

use crate::Runtime::Report;

/// Force the branch onto `Source`, reporting a refusal rather than failing.
pub fn Fn(Handle:&git2::Repository, Name:&str) {

	let RefSpec = format!("+refs/heads/{0}:refs/heads/{0}", Name);

	match crate::Repository::Remote::Push::Fn(&Handle, "Source", &RefSpec) {
		Ok(()) => {},

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),

				Word::Upstream,

				&Cause,
			);
		},
	}
}
