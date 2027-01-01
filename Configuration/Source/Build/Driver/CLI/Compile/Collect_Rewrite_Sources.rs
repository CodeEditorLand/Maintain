//! # Build::Driver::CLI::Compile::Collect_Rewrite_Sources: Collects every source asset under `Dir` into `Out`.
//!
//! ## Contract
//!
//! - `Fn(Dir, Out) -> Result<(), String>`: recursively collects every file
//!   under `Dir` into `Out` through the shared `Hosted::Walk::FilesAnyResult`
//!   owner; an unreadable directory or entry is refused with the walker error
//!   so the Rest tree digest can never be keyed on a partial rewrite asset set.
//!
//! ## Limits
//!
//! - Regular files only; directory entries are walked, not collected.

/// Collects every file under `Dir` into `Out`: the Rest rewrite tree embeds
/// `.ts` and `.cts` programs, `.css` sheets, `.html`/`.md` webview anchors and
/// replacements, so every one of them is an input to the compiled tree.
///
/// # Errors
///
/// Returns `<path>: <error>` when a directory cannot be read, an entry cannot
/// be enumerated or a path's metadata cannot be read.
pub(crate) fn Fn(
	Dir:&std::path::Path,

	Out:&mut Vec<std::path::PathBuf>,
) -> Result<(), String> {

	Out.extend(Hosted::Walk::FilesAnyResult::Fn(Dir, &[])?);

	Ok(())
}

use std::path::PathBuf;

use crate::{
	Build::Driver::CLI::{
		Resolve::{
			Build::Fn as Build,
		},
	},
};

use self::Fn as Collect_Rewrite_Sources;
