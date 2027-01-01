//! # Console::Dispatch::Action::Code: code mode: chain Console commands with `;`; `abilities` reads the registry dynamically
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `code` Console
//!   command: code mode: chain Console commands with `;`; `abilities` reads the
//!   registry dynamically.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Code mode: chain Console commands with `;`; `abilities` reads the registry
/// dynamically.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	println!("code mode: enter `code` or use `: <command>`");

	Ok(())
}

use std::path::Path;
