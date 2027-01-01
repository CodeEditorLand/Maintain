//! # Repository::Upkeep::Commit::Reset::Write::Track: point the branch at its fork upstream
//!
//! ## Contract
//!
//! - `Fn(Handle:&git2::Repository, Name:&str)`: set the upstream of local
//!   branch `Name` to `Source/<Name>`.
//! - `MUST NOT` return an error; a missing branch returns and a refused write
//!   is warned (mechanism: `Take_Ok_Or` -> `return`, `match` ->
//!   `Report::Warn`).
//!
//! ## Limits
//!
//! - Does not check that `Source/<Name>` exists on the `Source` remote;
//!   `set_upstream` records the ref name only.
//!
//! Because: a reset moves the local branch onto the parent tip while the
//! branch is published on the fork, so `Source/<Name>` is the copy the tree
//! pulls from.

/// Point `Name` at the fork branch it is now published as.
pub fn Fn(Handle:&git2::Repository, Name:&str) {

	let mut Found = M!(Take_Ok_Or(
		Handle.find_branch(Name, git2::BranchType::Local),

		Found,

		_,

		return
	));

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

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::Report;
