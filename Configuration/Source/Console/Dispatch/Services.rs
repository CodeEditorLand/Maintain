//! # Console::Dispatch::Services: derived VSCode services
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `services`
//!   Console command: derived VSCode services.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

use std::path::Path;

/// Derived VSCode services.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	super::super::List_Services(&Path, Words.get(1).copied())?;

	Ok(())
}
