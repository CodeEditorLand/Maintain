//! # Console::Dispatch::VSCode::Conditions: derived VSCode conditions
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `conditions`
//!   Console command: derived VSCode conditions.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Derived VSCode conditions.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = Store::Contract::Condition::Read(&Path)?;

	println!("{} condition(s)", Rows.len());

	for Each in Rows.iter().take(12) {
		println!(
			"  {:<18} {}:{}",

			Each.Kind,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

use std::path::Path;
