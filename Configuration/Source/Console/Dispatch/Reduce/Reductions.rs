//! # Console::Dispatch::Reduce::Reductions: reducer event journal
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `reductions`
//!   Console command: reducer event journal.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Reducer event journal.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = Store::Flow::Reduction::Read(&Path)?;

	println!("{} reduction(s)", Rows.len());

	for Each in Rows.iter().rev().take(12) {
		println!(
			"  {:<20} #{} {} touch(es) {}",

			Each.Reducer,

			Each.Seq,

			Each.Touches.len(),

			Each.Output_Digest.chars().take(12).collect::<String>()
		);
	}

	Ok(())
}

use std::path::Path;
