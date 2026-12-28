//! # Console::Dispatch::VSCode::Service: one service (symbol, side, dependents, module:line)
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Words>, <Watched>) -> Result<(), String>`: the `service`
//!   Console command: one service (symbol, side, dependents, module:line).
//!
//! ## Limits
//!
//! - Owns one Console command arm; the dispatcher is `Console::Dispatch::Fn`.

/// One service (symbol, side, dependents, module:line).
pub(crate) fn Fn(
	Path:&Path,

	Words:&[&str],

	Watched:&mut usize,
) -> Result<(), String> {

	if Words.len() < 2 {
		println!("usage: service <id>");

		return Ok(());
	}

	let Rows = crate::Build::Contract::Fact::Read::Fn(
		&Path,

		"services",

		Store::Contract::Service::Read,
	)?;

	let Found:Vec<_> = Rows.iter().filter(|Each| Each.ID == Words[1]).collect();

	if Found.is_empty() {
		println!("service `{}` is absent", Words[1]);
	}

	for Each in Found {
		println!(
			"{} symbol={} side={} dependents={} at {}:{}",

			Each.ID,

			Each.Symbol,

			Each.Side,

			Each.Dependents,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}

use std::path::Path;
