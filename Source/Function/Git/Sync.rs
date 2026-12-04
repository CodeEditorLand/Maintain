//=============================================================================//
// File Path: Element/Maintain/Source/Function/Git/Sync.rs
//=============================================================================//
// Module: Sync
//
// Brief Description: Copy `.gitmodules` URLs into the repository config.
//
// WHY THIS EXISTS:
// ================
//
// A submodule's URL is committed in `.gitmodules` and copied into the
// repository configuration when the submodule is cloned. When the committed
// URL is corrected, the local copy keeps the old one, so a fetch keeps
// talking to the wrong remote. Writing the declaration over the local copy
// repairs that without a re-clone, and libgit2 can write it.
//
// WHAT IT REFUSES:
// ================
//
// - A URL of its own: the declaration is the authority, and this module
//   never rewrites `.gitmodules`.
// - An empty URL: a declaration with no remote is skipped rather than
//   written as an empty string.
// - A write on a plan: `DryRun` reports the count and returns.
//=============================================================================//

use crate::Interface::{
	Error::{Error, Result},
	Git::{Repository::Repository, Submodule::Submodule},
};

/// Write every declared submodule URL into `Target`'s configuration.
pub fn Apply(Target:&Repository, DryRun:bool) -> Result<String> {
	let Declared = crate::Function::Git::Submodules::Fn(Target)?;

	if Declared.is_empty() {
		return Ok("no submodules".to_string());
	}

	let Named:Vec<&Submodule> = Declared
		.iter()
		.filter(|Each| !Each.Url.is_empty())
		.collect();

	if Named.is_empty() {
		return Ok("no submodule URLs to write".to_string());
	}

	if DryRun {
		return Ok(format!("would write {} submodule URLs", Named.len()));
	}

	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Error::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let mut Settings = Handle.config().map_err(|Cause| {
		Error::Git(format!("config {}: {}", Target.Path.display(), Cause))
	})?;

	let Count = Named.len();

	for Each in Named {
		let Key = format!("submodule.{}.url", Each.Name);

		Settings.set_str(&Key, &Each.Url).map_err(|Cause| {
			Error::Git(format!("set {}: {}", Key, Cause))
		})?;
	}

	Ok(format!("wrote {} submodule URLs", Count))
}
