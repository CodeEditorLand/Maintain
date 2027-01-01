//! # Console::Dispatch::Key::Checks: Check rows (id, severity, subject, message)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `checks`
//!   Console command: Check rows (id, severity, subject, message).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Check rows (id, severity, subject, message).
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Rows = M!(Store::Build::Check::Read(&Path) |> Default);

	println!("{} check(s)", Rows.len());

	for Each in Rows {
		println!(
			"{:<28} {:<10} {:<36} {}",
			Each.ID, Each.Severity, Each.Subject, Each.Message
		);
	}

	Ok(())
}

use std::path::Path;
