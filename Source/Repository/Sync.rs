//! # Repository::Sync: copy `.gitmodules` URLs into the repository config
//!
//! ## What this is
//!
//! Every declared submodule URL written over the local copy in one
//! repository's configuration.
//!
//! ## Why it exists
//!
//! A submodule's URL is committed in `.gitmodules` and copied into the
//! repository configuration when the submodule is cloned. When the
//! committed URL is corrected, the local copy keeps the old one, so a fetch
//! keeps talking to the wrong remote. Writing the declaration over the
//! local copy repairs that without a re-clone, and libgit2 can write it.
//!
//! ## What it refuses
//!
//! - A URL of its own: the declaration is the authority, and this module never
//!   rewrites `.gitmodules`.
//! - An empty URL: a declaration with no remote is skipped rather than written
//!   as an empty string.
//! - A write on a plan: `DryRun` reports the count and returns.

use crate::Runtime::Error::{Enum, Result::Type};

/// Write every declared submodule URL into `Target`'s configuration.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	let Declared = crate::Repository::Submodules::Fn(Target)?;

	if Declared.is_empty() {
		return Ok("no submodules".to_string());
	}

	let Named:Vec<&crate::Repository::Submodule::Struct> =
		Declared.iter().filter(|Each| !Each.URL.is_empty()).collect();

	if Named.is_empty() {
		return Ok("no submodule URLs to write".to_string());
	}

	if DryRun {
		return Ok(format!("would write {} submodule URLs", Named.len()));
	}

	let Handle = git2::Repository::open(&Target.Path).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})?;

	let mut Settings = Handle.config().map_err(|Cause| {
		Enum::Git(format!("config {}: {}", Target.Path.display(), Cause))
	})?;

	let Count = Named.len();

	Named.iter().try_for_each(|Each| {
		let Key = format!("submodule.{}.url", Each.Name);

		Settings
			.set_str(&Key, &Each.URL)
			.map_err(|Cause| Enum::Git(format!("set {}: {}", Key, Cause)))
	})?;

	Ok(format!("wrote {} submodule URLs", Count))
}
