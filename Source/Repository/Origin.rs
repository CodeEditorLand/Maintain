//! # Repository::Origin: every `origin` remote renamed to `Source`
//!
//! ## What this is
//!
//! The `Origin` operation: for every repository of the tree, a remote named
//! `origin` is renamed to `Source`, the one spelling this tree uses.
//!
//! ## Why it exists
//!
//! A clone made by `git clone` names its remote `origin`, while the tree's
//! convention is `Source` for the fork it publishes to and `Parent` for the
//! upstream it mirrors. A repository carrying `origin` is invisible to every
//! verb that reads `Source`, so the rename restores the convention without
//! deleting and re-adding the remote - the fetch refspec, the tracking
//! branches and every other configuration key move with the name.
//!
//! ## What it refuses
//!
//! - A repository with no `origin`: reported and left alone.
//! - A repository carrying both `origin` and `Source`: reported and left
//!   alone, because a rename would collide with the existing fork remote.
//! - A write on `--DryRun`: the plan is printed and no name moves.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Runtime::Error::{Enum, Result::Type};

/// Rename every repository's `origin` remote to `Source`.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let HasOrigin = Handle.find_remote("origin").is_ok();

	let HasSource = Handle.find_remote("Source").is_ok();

	match (HasOrigin, HasSource) {
		(false, _) => Ok("no origin, left alone".to_string()),

		(true, true) => Ok("origin and Source both present, left alone".to_string()),

		(true, false) => match DryRun {
			true => Ok("would rename origin to Source".to_string()),

			false => {
				let Problems =
					Handle.remote_rename("origin", "Source").map_err(|Cause| {
						Enum::Git(format!(
							"rename origin {}: {}",
							Target.Name, Cause
						))
					})?;

				match Problems.len() {
					0 => Ok("renamed origin to Source".to_string()),

					Count => {
						let Named:Vec<String> = Problems
							.iter()
							.filter_map(|Each| Each.ok().flatten())
							.map(|Each| Each.to_string())
							.collect();

						Ok(format!(
							"renamed origin to Source, {} refspec(s) left: {}",
							Count,
							Named.join(", ")
						))
					},
				}
			},
		},
	}
}
