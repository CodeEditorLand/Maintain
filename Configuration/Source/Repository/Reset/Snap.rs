//! # Repository::Reset::Snap: put every submodule back on its pin
//!
//! ## What this is
//!
//! The recursive `git submodule update` of a reset: every initialised
//! submodule is moved back to the commit the parent's index records, and
//! its own children follow.
//!
//! ## Why it exists
//!
//! A reset checks out the parent tree, whose gitlinks name the commits the
//! superproject pins. The work tree must match those links, not the tips the
//! submodule repositories happen to be on.
//!
//! ## What it refuses
//!
//! - A submodule that cannot be opened: skipped, because there is nothing to
//!   update.
//! - A refused update: reported, not fatal; one submodule must not end the
//!   reset of the others.
//!
//! Implementation detail: `Fn` is the only function here.

use ::Report::Word;

use crate::Runtime::Report;

/// Move every initialised submodule back to the pin this index records.
pub fn Fn(Handle:&git2::Repository) {
	let Each = match Handle.submodules() {
		Ok(Found) => Found,

		Err(_) => return,
	};

	for mut Found in Each {
		let Name = Found.name().unwrap_or("?").to_string();

		let Opened = match Found.open() {
			Ok(Child) => {
				Fn(&Child);

				true
			},

			Err(_) => false,
		};

		if !Opened {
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
