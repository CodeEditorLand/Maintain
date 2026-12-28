//! # Repository::Upkeep::Commit::Reset::Write::Retire: drop the superseded `Previous` branch
//!
//! ## Contract
//!
//! - `Fn(Handle:&git2::Repository, Name:&str)`: delete the local `Previous`
//!   branch and, when `refs/remotes/Source/Previous` exists, delete it on
//!   `Source`.
//! - `MUST NOT` delete `Previous` when `Name` is itself `Previous` (mechanism:
//!   `if Each == Name { continue; }`).
//! - `MUST NOT` return an error; a refused remote deletion is warned
//!   (mechanism: `match` on `Result` -> `Report::Warn`).
//!
//! ## Limits
//!
//! - Does not report a failed local deletion; the error is ignored (mechanism:
//!   `Err(_) => {}`).
//! - Does not ask `Source` about the branch when `refs/remotes/Source/Previous`
//!   is absent; that tracking ref is the only test.
//!
//! Because: `Previous` is the retired spelling of the published branch, and
//! deleting an absent ref is an error the caller would have to read as
//! success.

/// Retire the superseded `Previous`, locally and on `Source`.
pub fn Fn(Handle:&git2::Repository, Name:&str) {

	for Each in ["Previous"] {
		if Each == Name {
			continue;
		}

		match Handle.find_reference(&format!("refs/heads/{}", Each)) {
			Ok(mut Found) => {
				match Found.delete() {
					Ok(()) => {
						Report::Detail(Word::Branch, &["retired", Each]);
					},

					Err(_) => {},
				}
			},

			Err(_) => {},
		}

		// Only ask the fork to drop a branch it actually has: deleting an
		// absent ref is an error the caller would have to read as success.
		if Handle
			.find_reference(&format!("refs/remotes/Source/{}", Each))
			.is_err()

		{
			continue;
		}

		match crate::Repository::RemoteAccess::Access::Remote::Push::Fn(
			&Handle,

			"Source",

			&format!(":refs/heads/{}", Each),
		) {
			Ok(()) => {},

			Err(Cause) => {
				Report::Warn(
					&Handle.path().display().to_string(),

					Word::Branch,

					&format!("retire {} on Source: {}", Each, Cause),
				);
			},
		}
	}
}

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::Report;
