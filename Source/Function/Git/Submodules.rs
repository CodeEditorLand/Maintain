//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/Submodules.rs
//=============================================================================//
// Module: Submodules
//
// Brief Description: What one repository declares as a submodule.
//
// WHY THIS EXISTS:
// ================
//
// `.gitmodules` is committed and the repository configuration is not, so
// the two can disagree: a clone carries the declaration and none of the
// local state that makes it real. Reading both means a verb can say which
// submodules exist on disk and which are only declared, instead of failing
// the moment one has never been initialised.
//
// WHAT IT REFUSES:
// ================
//
// - A failure for an uninitialised submodule: it is reported as declared
//   and not initialised, which is the fact a person needs to act on.
// - A guessed name: a submodule with no section name is skipped rather
//   than reported under an empty one.
// - A configuration read for its own sake: `.gitmodules` is consulted only
//   for a submodule libgit2 already reports.
//=============================================================================//

use std::path::Path;

use crate::Interface::{
	Error::{Error, Result},
	Git::{Repository::Repository, Submodule::Submodule},
};

/// The submodules one repository declares, initialised or not.
pub fn Fn(Target:&Repository) -> Result<Vec<Submodule>> {
	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Error::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let Listed = Handle.submodules().map_err(|Cause| {
		Error::Git(format!("submodules {}: {}", Target.Path.display(), Cause))
	})?;

	let Declared = Read(&Target.Path);
	let mut Found:Vec<Submodule> = Vec::new();

	for Each in Listed {
		let Name = Each.name().unwrap_or_default().to_string();

		if Name.is_empty() {
			continue;
		}

		let Url = Remote(&Declared, &Name)
			.or_else(|| Each.url().ok().flatten().map(str::to_string))
			.unwrap_or_default();

		let Ignored = Rule(&Declared, &Name)
			|| Each.ignore_rule() != git2::SubmoduleIgnore::None;

		Found.push(Submodule {
			Name,
			Path: Each.path().to_path_buf(),
			Url,
			Ignored,
			Initialised: Each.open().is_ok(),
		});
	}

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

/// The URL the declaration names for `Name`.
fn Remote(Settings:&Option<git2::Config>, Name:&str) -> Option<String> {
	Settings
		.as_ref()?
		.get_string(&format!("submodule.{}.url", Name))
		.ok()
}

/// Whether the declaration asks git to ignore `Name`'s changes.
fn Rule(Settings:&Option<git2::Config>, Name:&str) -> bool {
	Settings
		.as_ref()
		.and_then(|Found| {
			Found
				.get_string(&format!("submodule.{}.ignore", Name))
				.ok()
		})
		.is_some_and(|Value| Value != "none")
}
