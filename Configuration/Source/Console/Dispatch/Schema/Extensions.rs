//! # Console::Dispatch::Schema::Extensions: extension points (id, owner, module:line)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `extensions`
//!   Console command: extension points (id, owner, module:line).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Extension points (id, owner, module:line).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	for Each in Store::Interface::ExtensionPoint::Read(&Path)? {
		println!(
			"{} owner={} module={}:{}",

			Each.ID,

			Each.Owner,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

use std::path::Path;
