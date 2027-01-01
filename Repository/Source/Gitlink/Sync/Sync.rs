//! # Repository::Gitlink::Sync::Sync: copy `.gitmodules` URLs into the repository config
//!
//! ## Contract
//!
//! - `Fn(Target:&Repository::RepositoryRepository, DryRun:bool) ->
//!   Type<String>`: write every declared non-empty submodule URL over
//!   `submodule.<Name>.url` in `Target`'s git config and return a status line.
//! - `MUST` treat `.gitmodules` as the authority and never rewrite it
//!   (mechanism: the only write is `Settings.set_str`).
//! - `MUST NOT` write when `DryRun` is true; the count is returned (mechanism:
//!   `if DryRun` -> `return Ok(format!(...))`).
//! - `MUST` skip a declaration whose URL is empty (mechanism: `filter(|Each|
//!   !Each.URL.is_empty())`).
//! - Refuses a submodule-list, handle, config or key-write failure as
//!   `Enum::Git` (mechanism: `Result` via `?` and `map_err`).
//!
//! ## Limits
//!
//! - Does not remove a local URL whose declaration was deleted.
//! - Does not validate the URL or check that the remote is reachable.
//! - Does not report each key written; it returns one summary line.
//!
//! Because: a submodule's URL is committed in `.gitmodules` and copied into
//! the repository configuration at clone time, so a corrected declaration
//! leaves the local copy pointing at the old remote.

/// Write every declared submodule URL into `Target`'s configuration.
///
/// # Errors
///
/// Returns `Enum::Git` when the submodule list, repository handle or config
/// cannot be read, or when a `submodule.<Name>.url` key cannot be written.
pub fn Fn(
	Target: &crate::RepositoryRepository,

	DryRun: bool,
) -> ErrorResultType<String> {
	let Declared = crate::Gitlink::Declare::Submodules::Fn(Target)?;

	if Declared.is_empty() {
		return Ok("no submodules".to_string());
	}

	let Named: Vec<&crate::Gitlink::Declare::Submodule::DeclareSubmodule> =
		Declared.iter().filter(|Each| !Each.URL.is_empty()).collect();

	if Named.is_empty() {
		return Ok("no submodule URLs to write".to_string());
	}

	if DryRun {
		return Ok(format!("would write {} submodule URLs", Named.len()));
	}

	let Handle = crate::Read::Locate::Handle::Fn(Target)?;

	let mut Settings = Handle.config().map_err(|Cause| {
		RuntimeErrorEnum::Git(format!(
			"config {}: {}",
			Target.Path.display(),
			Cause
		))
	})?;

	let Count = Named.len();

	Named.iter().try_for_each(|Each| {
		let Key = format!("submodule.{}.url", Each.Name);

		Settings.set_str(&Key, &Each.URL).map_err(|Cause| {
			RuntimeErrorEnum::Git(format!("set {}: {}", Key, Cause))
		})
	})?;

	Ok(format!("wrote {} submodule URLs", Count))
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
