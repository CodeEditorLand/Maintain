//! # Console::Dispatch::Schema::Schemas: derived VSCode declarations
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `schemas`
//!   Console command: derived VSCode declarations.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Derived VSCode declarations.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = crate::Build::Contract::Fact::Read::Fn(
		&Path,

		"schemas",

		Store::Contract::Schema::Read,
	)?;

	println!("{} schema record(s)", Rows.len());

	for Each in Rows.iter().take(12) {
		println!("  {:<12} {:<48} {}", Each.Kind, Each.ID, Each.Module);
	}

	Ok(())
}

use std::path::Path;
