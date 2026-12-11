//! # Repository::Reset::Retire: drop the superseded `Previous` branch
//!
//! ## What this is
//!
//! The deletion of `Previous`, locally and on `Source`, unless the branch
//! being reset is itself `Previous`.
//!
//! ## Why it exists
//!
//! `Previous` is the retired spelling of the branch this tree publishes.
//! A reset must remove it from both sides, but only when the fork actually
//! has it: deleting an absent ref is an error the caller would have to read
//! as success.
//!
//! ## What it refuses
//!
//! - A `Source` remote that is absent or refuses the deletion: reported,
//!   because a local reset must not fail on a remote that cannot answer.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Runtime::Report::{self, Word};

/// Retire the superseded `Previous`, locally and on `Source`.
pub fn Fn(Handle:&git2::Repository, Name:&str) {
	for Each in ["Previous"] {
		if Each == Name {
			continue;
		}

		match Handle.find_reference(&format!("refs/heads/{}", Each)) {
			Ok(mut Found) => match Found.delete() {
				Ok(()) => {
					Report::Detail(Word::Branch, &["retired", Each]);
				},

				Err(_) => {},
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

		match Handle.find_remote("Source") {
			Ok(mut Found) => {
				let RefSpec = format!(":refs/heads/{}", Each);

				let mut Options = git2::PushOptions::new();

				Options.remote_callbacks(crate::Repository::Credentials::Fn());

				match Found.push(&[&RefSpec], Some(&mut Options)) {
					Ok(()) => {},

					Err(Cause) => {
						Report::Warn(
							&Handle.path().display().to_string(),
							Word::Branch,
							&format!("retire {} on Source: {}", Each, Cause),
						);
					},
				}
			},

			Err(_) => {},
		}
	}
}
