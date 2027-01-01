//! # Console::Dispatch::Graph::Touches: rail touch journal
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `touches`
//!   Console command: rail touch journal.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Rail touch journal.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Rows = Store::Flow::Rail::Read_Touches::Fn(&Path)?;

	println!("{} touch(es)", Rows.len());

	for Each in Rows.iter().rev().take(16) {
		println!(
			"  {:<44} {} {} #{}",
			Each.Rail, Each.Event, Each.State, Each.Seq
		);
	}

	Ok(())
}

use std::path::Path;
