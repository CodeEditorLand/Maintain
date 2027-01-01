//! # Repository::Upkeep::Health::Hook: point a repository at its tracked `.githooks`
//!
//! ## Contract
//!
//! - `Fn(Target: &Repository::RepositoryRepository, DryRun: bool) ->
//!   Type<String>`: set `core.hooksPath=.githooks` for `Target` and mark
//!   tracked hooks executable, or return what it would do.
//! - `MUST NOT` touch a vendored tree or a repository without `.githooks`
//!   (mechanism: early `return` on `Vendored::Fn` and `Folder.is_dir()`).
//! - `MUST NOT` write config when `DryRun` is true (mechanism: early `return`
//!   before opening the handle).
//! - Refuses a failed open, config read or config write as `Enum::Git`
//!   (mechanism: `Result` via `?` and `map_err`).
//!
//! ## Limits
//!
//! - Does not create `.githooks` or copy hook files into it.
//! - Does not verify that the files it marks are valid hook scripts.
//!
//! Implementation detail: `Key::Const` and `Tracked::Const` are private
//! constants used only by `Fn`.

pub mod Mark;

pub mod Key;

pub mod Tracked;

pub mod Vendored;

/// Point `Target` at its tracked hooks, or report what it would do.
///
/// # Errors
///
/// Returns `Enum::Git` when the repository cannot be opened, its config
/// cannot be read, or `core.hooksPath` cannot be set.
pub fn Fn(
	Target: &crate::RepositoryRepository,

	DryRun: bool,
) -> ErrorResultType<String> {
	if Vendored::Fn(&Target.Path) {
		return Ok("vendored tree, left alone".to_string());
	}

	let Folder = Target.Path.join(Tracked::Const);

	if !Folder.is_dir() {
		return Ok(format!("no {}, left alone", Tracked::Const));
	}

	if DryRun {
		return Ok(format!("would set {}={}", Key::Const, Tracked::Const));
	}

	let Handle = crate::Read::Locate::Handle::Fn(Target)?;

	let mut Settings = Handle.config().map_err(|Cause| {
		RuntimeErrorEnum::Git(format!(
			"config {}: {}",
			Target.Path.display(),
			Cause
		))
	})?;

	Settings.set_str(Key::Const, Tracked::Const).map_err(|Cause| {
		RuntimeErrorEnum::Git(format!("set {}: {}", Key::Const, Cause))
	})?;

	Ok(format!(
		"set {}={}, {} hooks marked executable",
		Key::Const,
		Tracked::Const,
		Mark::Fn(&Folder)
	))
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
