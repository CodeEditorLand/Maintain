//! # Console::Dispatch::Reduce::Derive: derive Feature rows from capabilities, routes and schemas and write them (Feature::Derive)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `derive`
//!   Console command: derive Feature rows from capabilities, routes and schemas
//!   and write them (Feature::Derive).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Derive Feature rows from capabilities, routes and schemas and write them
/// (Feature::Derive).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = Store::Contract::Feature::Derive::Fn(&Path)?;

	println!(
		"derive features -> {} row(s) written from {} derived",

		Store::Contract::Feature::Write(&Path, &Rows)?,

		Rows.len()
	);

	Ok(())
}

use std::path::Path;
