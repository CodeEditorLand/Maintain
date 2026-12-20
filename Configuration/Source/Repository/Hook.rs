//! # Repository::Hook: point a repository at its tracked `.githooks`
//!
//! ## Contract
//!
//! - `Fn(Target: &Repository::Struct, DryRun: bool) -> Type<String>`: set
//!   `core.hooksPath=.githooks` for `Target` and mark tracked hooks executable,
//!   or return what it would do.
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
//! Implementation detail: `Key` and `Tracked` are private constants used only
//! by `Fn`.

use crate::Runtime::Error::{Enum, Result::Type};

pub mod Mark;

pub mod Vendored;

/// The configuration key that points a repository at its hooks.
const Key:&str = "core.hooksPath";

/// The tracked directory the key points at.
const Tracked:&str = ".githooks";

/// Point `Target` at its tracked hooks, or report what it would do.
///
/// # Errors
///
/// Returns `Enum::Git` when the repository cannot be opened, its config
/// cannot be read, or `core.hooksPath` cannot be set.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {

	if Vendored::Fn(&Target.Path) {
		return Ok("vendored tree, left alone".to_string());
	}

	let Folder = Target.Path.join(Tracked);

	if !Folder.is_dir() {
		return Ok(format!("no {}, left alone", Tracked));
	}

	if DryRun {
		return Ok(format!("would set {}={}", Key, Tracked));
	}

	let Handle = crate::Repository::Handle::Fn(Target)?;

	let mut Settings = Handle.config().map_err(|Cause| {
		Enum::Git(format!("config {}: {}", Target.Path.display(), Cause))
	})?;

	Settings
		.set_str(Key, Tracked)
		.map_err(|Cause| Enum::Git(format!("set {}: {}", Key, Cause)))?;

	let Marked = Mark::Fn(&Folder);

	Ok(format!("set {}={}, {} hooks marked executable", Key, Tracked, Marked))
}
