//! # Console::Dispatch::Schema::Needs: Need rows: tool -> single Use door, reason, gate
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `needs`
//!   Console command: Need rows: tool -> single Use door, reason, gate.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Need rows: tool -> single Use door, reason, gate.
pub(crate) fn Fn(
	Path: &Path,

	Words: &[&str],

	Watched: &mut usize,
) -> Result<(), String> {
	let Rows = M!(Store::Workflow::Need::Read(&Path) |> Default);

	println!("{} need(s)", Rows.len());

	for Each in &Rows {
		println!(
			"  {:<14} use={} reason={} gate={}",
			Each.Tool, Each.Use, Each.Reason, Each.Gate
		);
	}

	Ok(())
}

use std::path::Path;
