//! # Repository::Gitlink::Declare::Submodules: what one repository declares as a submodule
//!
//! ## Contract
//!
//! - `Fn(Target:&Repository::RepositoryRepository) ->
//!   Type<Vec<Submodule::DeclareSubmodule>>`: read the committed `.gitmodules`,
//!   return every declared submodule with its path, URL, ignore rule and
//!   whether `<Path>/.git` exists, sorted by name.
//! - `MUST` read the declaration as a file, not through libgit2's submodule
//!   enumeration (mechanism: `git2::Config::open` on `.gitmodules`; nothing
//!   opens the object database).
//! - `MUST` report a declared submodule with no repository on disk as
//!   `Initialised: false` rather than failing (mechanism: the `.git` existence
//!   check).
//! - `MUST` skip a section with no `path` key (mechanism: `get_string` `Err` ->
//!   `continue`).
//! - Refuses an unreadable `.gitmodules` entry list as `Enum::Git` (mechanism:
//!   `Result` via `map_err` and `?`).
//!
//! ## Limits
//!
//! - Does not report a missing or unopenable `.gitmodules`; it returns an empty
//!   list (mechanism: `Load::Read::Fn` returns `None`).
//! - Does not validate a URL; a missing `url` key yields an empty string.
//! - Does not read the gitlink commit or check the remote.
//! - Does not report an entry whose name is not valid UTF-8; it is skipped.
//!
//! Because: the declaration is a file whose keys answer three facts, and
//! libgit2's enumeration resolved every submodule's gitlink through the object
//! database at a cost the file does not have.
//!
//! Implementation detail: `Load::Read::Fn` is used by `Fn` alone.

pub mod Load;

/// The submodules one repository declares, initialised or not.
///
/// # Errors
///
/// Returns `Enum::Git` when the `.gitmodules` entries cannot be listed or
/// iterated.
pub fn Fn(
	Target: &crate::RepositoryRepository,
) -> ErrorResultType<Vec<crate::Gitlink::Declare::Submodule::DeclareSubmodule>>
{
	let mut Found: Vec<crate::Gitlink::Declare::Submodule::DeclareSubmodule> =
		Vec::new();

	let Settings = M!(Let_Some(
		crate::Gitlink::Declare::Submodules::Load::Read::Fn(&Target.Path),
		Settings,
		{
			return Ok(Found);
		}
	));

	let mut Names: Vec<String> = Vec::new();

	let mut Entries = Settings.entries(None).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!(
			"submodules {}: {Cause}",
			Target.Path.display()
		))
	})?;

	loop {
		let Each = match Entries.next() {
			Some(Ok(Each)) => Each,

			Some(Err(Cause)) => {
				return Err(RuntimeErrorEnum::Git(format!(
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

		Found.push(crate::Gitlink::Declare::Submodule::DeclareSubmodule {
			Ignored,

			Initialised,

			Name,

			Path: PathBuf::from(Path),

			URL,
		});
	}

	Found.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	Ok(Found)
}

use std::path::PathBuf;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
