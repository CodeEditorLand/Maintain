//! # Repository::Configure::Adopt: point the publishing defaults at `Source`
//!
//! ## What this is
//!
//! The write of `remote.pushDefault`, and of the `remote` and `merge` keys
//! of the `Current` and `Integration` branches that exist, to `Source`.
//!
//! ## Why it exists
//!
//! A repository holding both `Parent` and `Source` has no push destination
//! until one is named: `git push` refuses rather than guessing. The fork is
//! the copy this tree publishes to, so the default is written here once and
//! every branch that exists follows it.
//!
//! ## What it refuses
//!
//! - A repository whose config cannot be opened: `false`, so the caller
//!   reports the missing default rather than aborting the tree.
//! - A branch that does not exist: skipped, because writing its upstream
//!   would name a ref that is not there.
//!
//! Implementation detail: `Fn` is the only function here.

/// Point the publishing defaults at `Source`: the push destination, and the
/// upstream of every branch this tree publishes.
pub fn Fn(Handle:&git2::Repository) -> bool {
	let mut Settings = match Handle.config() {
		Ok(Found) => Found,

		Err(_) => return false,
	};

	let Wrote = Settings.set_str("remote.pushDefault", "Source").is_ok();

	["Current", "Integration"]
		.iter()
		.filter(|Each| {
			Handle
				.find_reference(&format!("refs/heads/{}", Each))
				.is_ok()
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
