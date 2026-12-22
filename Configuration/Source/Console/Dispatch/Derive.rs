//! # Console::Dispatch::Derive: derive Feature rows from capabilities, routes and schemas and write them (Feature::Derive)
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

use std::path::Path;

/// Derive Feature rows from capabilities, routes and schemas and write them
/// (Feature::Derive).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = Store::Feature::Derive(&Path)?;

	println!(
		"derive features -> {} row(s) written from {} derived",

		Store::Feature::Write(&Path, &Rows)?,

		Rows.len()
	);

	Ok(())
}
