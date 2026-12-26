//! # Console::Dispatch::Graph::Ports: Port rows: lifecycle port hooks, contract and attached machine
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `ports`
//!   Console command: Port rows: lifecycle port hooks, contract and attached
//!   machine.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// Port rows: lifecycle port hooks, contract and attached machine.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = M!(Store::Workflow::Port::Read(&Path) |> Default);

	println!("{} port(s)", Rows.len());

	for Each in Rows {
		println!(
			"{} hooks={} machine={} contract={}",

			Each.ID,

			Each.Hooks.join(","),

			Each.Lifecycle,

			Each.Contract
		);
	}

	Ok(())
}

use std::path::Path;
