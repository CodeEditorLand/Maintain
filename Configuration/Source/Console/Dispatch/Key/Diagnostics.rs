//! # Console::Dispatch::Key::Diagnostics: last diagnostics
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `diagnostics`
//!   Console command: last diagnostics.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Last diagnostics.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = Store::Build::Check::Read_Diagnostics::Fn(&Path)?;

	println!("{} diagnostic(s)", Rows.len());

	for Each in &Rows {
		println!(
			"{}[{}]: {} at {}",

			Each.Severity.to_lowercase(),

			Each.Check,

			Each.Message,

			Each.Subject
		);
	}

	Ok(())
}

use std::path::Path;
