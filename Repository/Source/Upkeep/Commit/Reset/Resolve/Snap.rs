//! # Repository::Upkeep::Commit::Reset::Resolve::Snap: put every submodule back on its pin
//!
//! ## Contract
//!
//! - `Fn(Handle:&git2::Repository)`: recursively update every initialised
//!   submodule to the commit the parent's index records, then its children.
//! - `MUST` recurse into a submodule's own submodules (mechanism: `Fn(&Child)`
//!   on every opened submodule).
//! - `MUST NOT` return an error; a refused update is warned (mechanism: `match`
//!   on `Result` -> `Report::Warn`).
//!
//! ## Limits
//!
//! - Does not report a failure to list submodules; it returns silently
//!   (mechanism: `Take_Ok_Or` -> `return`).
//! - Does not report a submodule that cannot be opened; it is skipped
//!   (mechanism: `match Found.open()` -> `continue`).
//! - Does not recover a submodule whose name is not valid UTF-8; the warning
//!   uses `?`.
//!
//! Because: a reset checks out the parent tree, whose gitlinks name the
//! commits the superproject pins, and the work tree must match those links.

/// Move every initialised submodule back to the pin the parent index records.
pub fn Fn(Handle:&git2::Repository) {

	let Each = M!(Take_Ok_Or(Handle.submodules(), Found, _, return));

	for mut Found in Each {
		let Name = Found.name().unwrap_or("?").to_string();

		if !(match Found.open() {
			Ok(Child) => {
				Fn(&Child);

				true
			},

			Err(_) => false,
		}) {
			continue;
		}

		match Found.update(true, None) {
			Ok(()) => {},

			Err(Cause) => {
				Report::Warn(
					&Handle.path().display().to_string(),

					Word::Submodule,

					&format!("{}: {}", Name, Cause),
				);
			},
		}
	}
}

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::Report;
