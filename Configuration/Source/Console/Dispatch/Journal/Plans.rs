//! # Console::Dispatch::Journal::Plans: Plan rows
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `plans`
//!   Console command: Plan rows.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Plan rows.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	for Each in Store::Build::Plan::Read(&Path)? {
		println!(
			"{:<16} {:<24} {} {}",
			Each.ID, Each.Schema, Each.Digest, Each.Revision
		);
	}

	Ok(())
}

use std::path::Path;
