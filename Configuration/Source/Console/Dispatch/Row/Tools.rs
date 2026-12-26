//! # Console::Dispatch::Row::Tools: Tool rows: id, digest, reads, writes, gate
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `tools`
//!   Console command: Tool rows: id, digest, reads, writes, gate.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Tool rows: id, digest, reads, writes, gate.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = M!(Store::Knowledge::Tool::Read(&Path) |> Default);

	println!("{} tool(s)", Rows.len());

	for Each in Rows {
		println!(
			"{:<24} digest={} reads={} writes={} gate={}",

			Each.ID,

			Each.Digest,

			Each.Reads.join(","),

			Each.Writes.join(","),

			Each.Gate
		);
	}

	Ok(())
}

use std::path::Path;
