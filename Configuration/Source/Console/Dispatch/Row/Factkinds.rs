//! # Console::Dispatch::Row::Factkinds: FactKind rows: id, node, callee, arg, fields, claimed
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `factkinds`
//!   Console command: FactKind rows: id, node, callee, arg, fields, claimed.
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// FactKind rows: id, node, callee, arg, fields, claimed.
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	let Rows = M!(Store::Knowledge::FactKind::Read(&Path) |> Default);

	println!("{} fact kind(s)", Rows.len());

	for Each in Rows {
		println!(
			"{:<24} node={} callee={} arg={} fields={} claimed={}",

			Each.ID,

			Each.Node,

			Each.Callee,

			Each.Arg,

			Each.Field.join(","),

			Each.Claimed
		);
	}

	Ok(())
}

use std::path::Path;
