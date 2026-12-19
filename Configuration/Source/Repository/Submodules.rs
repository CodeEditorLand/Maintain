//! # Repository::Submodules: what one repository declares as a submodule
//!
//! ## What this is
//!
//! Every submodule one repository declares, read from the committed
//! `.gitmodules`, each with its path, URL, ignore rule and whether a
//! repository exists on disk.
//!
//! ## Why it exists
//!
//! `.gitmodules` is committed and the repository configuration is not, so the
//! two can disagree: a clone carries the declaration and none of the local
//! state that makes it real. Reading the declaration and checking the work tree
//! means a verb can say which submodules exist on disk and which are only
//! declared, instead of failing the moment one has never been initialised.
//!
//! The declaration is read as a file, not through libgit2's submodule
//! enumeration. That enumeration resolves each submodule's gitlink by
//! abbreviated object id, and a loose object database answers an abbreviated id
//! with one `access` per candidate object - so on this tree it was the whole
//! cost of every verb that walks the repositories, for three facts the file
//! already states.
//!
//! ## What it refuses
//!
//! - A failure for an uninitialised submodule: it is reported as declared and
//!   not initialised, which is the fact a person needs to act on.
//! - A guessed name: a section without a `path` is skipped rather than reported
//!   under an empty one.
//! - An object lookup: nothing here opens the object database.
//!
//! Implementation detail: `Read` is used by `Fn` alone.

use std::path::{Path, PathBuf};

use crate::Runtime::Error::{Enum, Result::Type};

/// The submodules one repository declares, initialised or not.
pub fn Fn(
	Target:&crate::Repository::Struct,
) -> Type<Vec<crate::Repository::Submodule::Struct>> {
	let mut Found:Vec<crate::Repository::Submodule::Struct> = Vec::new();

	let Settings = M!(Let_Some(Read(&Target.Path), Settings, {
		return Ok(Found);
	}));

	let mut Names:Vec<String> = Vec::new();

	let mut Entries = Settings.entries(None).map_err(|Cause| {
		Enum::Git(format!("submodules {}: {Cause}", Target.Path.display()))
	})?;

	loop {
		let Each = match Entries.next() {
			Some(Ok(Each)) => Each,

			Some(Err(Cause)) => {
				return Err(Enum::Git(format!(
					"submodules {}: {Cause}",
					Target.Path.display()
				)));
			},

			None => break,
		};

		let Ok(Name) = Each.name() else {
			continue;
		};

		let Rest = M!(Let_Some(Name.strip_prefix("submodule."), Rest, {
			continue;
		}));

		let (Name, Key) = M!(Let_Some(Rest.rsplit_once('.'), (Name, Key), {
			continue;
		}));

		match Key {
			"path" | "url" | "ignore" => {
				match Names.iter().any(|Each| Each == Name) {
					true => {},

					false => Names.push(Name.to_string()),
				}
			},

			_ => {},
		}
	}

	for Name in Names {
		let Path =
			match Settings.get_string(&format!("submodule.{}.path", Name)) {
				Ok(Each) => Each,

				// A section with no path declares nothing a walk can follow.
				Err(_) => continue,
			};

		let URL = M!(Settings
			.get_string(&format!("submodule.{}.url", Name))
			|> Default);

		let Ignored = Settings
			.get_string(&format!("submodule.{}.ignore", Name))
			.is_ok_and(|Value| Value != "none");

		// A checked-out submodule carries a `.git` of its own: a directory, or
		// a file that points at one inside the parent's git directory.
		let Initialised = Target.Path.join(&Path).join(".git").exists();

		Found.push(crate::Repository::Submodule::Struct {
			Ignored,

			Initialised,

			Name,

			Path:PathBuf::from(Path),

			URL,
		});
	}

	Found.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	Ok(Found)
}

/// Open the declaration file a repository commits, when it has one.
fn Read(At:&Path) -> Option<git2::Config> {
	let File = At.join(".gitmodules");

	if !File.is_file() {
		return None;
	}

	git2::Config::open(&File).ok()
}
