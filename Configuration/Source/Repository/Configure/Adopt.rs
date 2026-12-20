//! # Repository::Configure::Adopt: point the publishing defaults at `Source`
//!
//! ## Contract
//!
//! - `Fn(Handle) -> bool`: sets `remote.pushDefault` to `Source` and, for each
//!   existing local branch among `Current` and `Integration`, sets
//!   `branch.<name>.remote` to `Source` and `branch.<name>.merge` to
//!   `refs/heads/<name>`; returns true only when every write succeeded.
//! - `MUST` skip a branch that does not exist (mechanism:
//!   `find_reference(...).is_ok()` filter).
//! - Refuses to abort on an unopenable config: returns `false` so the caller
//!   warns (mechanism: `Take_Ok_Or(Handle.config(), ..., return false)`).
//!
//! ## Limits
//!
//! - Does not create branches; only existing ones get upstream keys.
//! - Does not report which write failed; it returns one bool.
//!
//! Because: a repository holding both `Parent` and `Source` has no push
//! destination until one is named, and the fork is the copy this tree
//! publishes to.

/// Point the publishing defaults at `Source`: the push destination, and the
/// upstream of every branch this tree publishes.
pub fn Fn(Handle:&git2::Repository) -> bool {

	let mut Settings = M!(Take_Ok_Or(Handle.config(), Found, _, return false));

	let Wrote = Settings.set_str("remote.pushDefault", "Source").is_ok();

	["Current", "Integration"]
		.iter()
		.filter(|Each| {
			Handle.find_reference(&format!("refs/heads/{}", Each)).is_ok()
		})
		.fold(Wrote, |Wrote, Each| {
			let Remote = Settings
				.set_str(&format!("branch.{}.remote", Each), "Source")
				.is_ok();

			let Merge = Settings
				.set_str(
					&format!("branch.{}.merge", Each),

					&format!("refs/heads/{}", Each),
				)
				.is_ok();

			Wrote && Remote && Merge
		})
}
